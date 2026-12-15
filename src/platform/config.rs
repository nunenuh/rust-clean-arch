use secrecy::SecretString;
use serde::Deserialize;

/// App settings, read once at startup from env vars (and `.env` if present).
///
/// Nested keys use `__`: `JWT__SECRET`, `HTTP__PORT`.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub psql_url: SecretString,
    pub jwt: JwtConfig,
    #[serde(default)]
    pub http: HttpConfig,
    #[serde(default)]
    pub log: LogConfig,
    #[serde(default)]
    pub rate_limit: RateLimitConfig,
    #[serde(default)]
    pub mail: MailConfig,
    #[serde(default)]
    pub worker: WorkerConfig,
}

/// Without `smtp_url`, mail is written to the log instead of sent.
#[derive(Debug, Clone, Deserialize)]
pub struct MailConfig {
    pub smtp_url: Option<SecretString>,
    #[serde(default = "default_mail_from")]
    pub from: String,
}

impl Default for MailConfig {
    fn default() -> Self {
        Self { smtp_url: None, from: default_mail_from() }
    }
}

/// `app worker`: how often it polls the outbox and how many messages it claims at once.
#[derive(Debug, Clone, Deserialize)]
pub struct WorkerConfig {
    #[serde(default = "default_poll_ms")]
    pub poll_ms: u64,
    #[serde(default = "default_batch")]
    pub batch: u64,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self { poll_ms: default_poll_ms(), batch: default_batch() }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: SecretString,
    #[serde(default = "default_access_ttl")]
    pub access_ttl_minutes: i64,
    #[serde(default = "default_refresh_ttl")]
    pub refresh_ttl_days: i64,
    /// A session ends this long after login, however often it refreshes.
    #[serde(default = "default_session_max")]
    pub session_max_days: i64,
}

/// Per client IP, on login, refresh, logout and register: `burst` calls at once,
/// then one more every `refill_seconds`.
#[derive(Debug, Clone, Deserialize)]
pub struct RateLimitConfig {
    #[serde(default = "default_burst")]
    pub burst: u32,
    #[serde(default = "default_refill_seconds")]
    pub refill_seconds: u64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self { burst: default_burst(), refill_seconds: default_refill_seconds() }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct HttpConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    /// Browser origins allowed to call the API, comma-separated (`https://app.example.com`).
    /// Empty: same-origin only.
    #[serde(default)]
    pub cors_origins: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogConfig {
    #[serde(default = "default_level")]
    pub level: String,
    #[serde(default)]
    pub json: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self { host: default_host(), port: default_port(), cors_origins: String::new() }
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self { level: default_level(), json: false }
    }
}

fn default_access_ttl() -> i64 {
    15
}
fn default_refresh_ttl() -> i64 {
    30
}
fn default_session_max() -> i64 {
    90
}
fn default_mail_from() -> String {
    "no-reply@example.com".into()
}
fn default_poll_ms() -> u64 {
    1000
}
fn default_batch() -> u64 {
    10
}
fn default_burst() -> u32 {
    10
}
fn default_refill_seconds() -> u64 {
    6
}
fn default_host() -> String {
    "127.0.0.1".into()
}
fn default_port() -> u16 {
    8080
}
fn default_level() -> String {
    "info".into()
}

impl Config {
    /// Load from `.env` (if present) and the process environment.
    pub fn load() -> Result<Self, config::ConfigError> {
        let _ = dotenvy::dotenv();
        Self::from_source(config::Environment::default().separator("__"))
    }

    /// Load from any `config` source. Used by `load` and by tests.
    pub fn from_source<S>(source: S) -> Result<Self, config::ConfigError>
    where
        S: config::Source + Send + Sync + 'static,
    {
        config::Config::builder().add_source(source).build()?.try_deserialize()
    }
}
