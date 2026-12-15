use anyhow::Context;
use app::cli::ModuleCommand;
use app::platform::{self, Config};
use clap::{Parser, Subcommand};
use migration::MigratorTrait;
use secrecy::ExposeSecret;

#[derive(Parser)]
#[command(name = "app", about = "rust-clean-arch reference app")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the HTTP server.
    Serve,
    /// Apply pending database migrations.
    Migrate,
    /// Deliver jobs and events from the outbox (ADR 0019 Events and jobs through a Postgres outbox).
    Worker,
    /// A module's own command, e.g. `app user create-admin --email a@b.io`.
    #[command(flatten)]
    Module(ModuleCommand),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let config = Config::load().context("load config")?;
    platform::telemetry::init(&config.log);

    match cli.command {
        Command::Serve => serve(config).await,
        Command::Migrate => migrate(&config).await,
        Command::Worker => worker(config).await,
        Command::Module(command) => run_module(config, command).await,
    }
}

async fn serve(config: Config) -> anyhow::Result<()> {
    let addr = format!("{}:{}", config.http.host, config.http.port);
    let app = app::build_app(config).await?;
    let listener = tokio::net::TcpListener::bind(&addr).await.with_context(|| format!("bind {addr}"))?;
    tracing::info!(%addr, "listening");
    // Connect info gives the rate limiter each client's IP.
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .with_graceful_shutdown(platform::shutdown::signal())
        .await?;
    Ok(())
}

async fn migrate(config: &Config) -> anyhow::Result<()> {
    let db = app::dbase::psql::connect(config.psql_url.expose_secret()).await.context("connect to Postgres")?;
    migration::psql::Migrator::up(&db, None).await.context("run migrations")?;
    tracing::info!("migrations applied");
    Ok(())
}

async fn run_module(config: Config, command: ModuleCommand) -> anyhow::Result<()> {
    let deps = app::startup::deps(config).await?;
    let output = app::cli::run(&app::startup::build(&deps), command).await?;
    println!("{output}");
    Ok(())
}

async fn worker(config: Config) -> anyhow::Result<()> {
    let (poll, batch) = (std::time::Duration::from_millis(config.worker.poll_ms), config.worker.batch);
    let deps = app::startup::deps(config).await?;
    let state = app::startup::build(&deps);
    let queue = std::sync::Arc::new(app::worker::PsqlQueue::new(deps.psql.clone()));
    let worker = app::worker::Worker::new(queue, app::worker::registry(&state), deps.clock.clone(), batch);
    tracing::info!("worker started");
    worker.run(poll, platform::shutdown::signal()).await;
    tracing::info!("worker stopped");
    Ok(())
}
