use migration::MigratorTrait;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use uuid::Uuid;

/// A fresh, migrated database for one test. Dropped by `TestDb::drop_db`, or on `Drop`
/// if the test panicked first.
pub(crate) struct TestDb {
    pub(crate) db: DatabaseConnection,
    admin: DatabaseConnection,
    base: String,
    name: String,
    dropped: bool,
}

impl TestDb {
    /// `None` when `TEST_PSQL_URL` is not set: the caller skips the test.
    pub(crate) async fn create() -> Option<Self> {
        let Ok(base) = std::env::var("TEST_PSQL_URL") else {
            eprintln!("skipped: set TEST_PSQL_URL to run Postgres tests");
            return None;
        };
        let admin = Database::connect(&base).await.expect("connect TEST_PSQL_URL");
        let name = format!("test_{}", Uuid::now_v7().simple());
        admin.execute_unprepared(&format!("CREATE DATABASE {name}")).await.expect("create test db");
        // From here on `Drop` cleans up, even if migrating panics.
        let url = format!("{}/{name}", base.rsplit_once('/').expect("url has a db name").0);
        let db = crate::dbase::psql::connect(&url).await.expect("connect test db");
        let t = Self { db, admin, base, name, dropped: false };
        migration::psql::Migrator::up(&t.db, None).await.expect("migrate test db");
        Some(t)
    }

    pub(crate) async fn drop_db(mut self) {
        let _ = self.db.clone().close().await;
        let _ = self.admin.execute_unprepared(&drop_sql(&self.name)).await;
        self.dropped = true;
    }
}

impl Drop for TestDb {
    /// Runs when a test panics before `drop_db`. `Drop` can't await, so the database is dropped
    /// from a short-lived thread with its own runtime.
    fn drop(&mut self) {
        if self.dropped {
            return;
        }
        let (base, sql) = (self.base.clone(), drop_sql(&self.name));
        let _ = std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
            rt.block_on(async {
                if let Ok(admin) = Database::connect(&base).await {
                    let _ = admin.execute_unprepared(&sql).await;
                }
            });
        })
        .join();
    }
}

fn drop_sql(name: &str) -> String {
    format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")
}
