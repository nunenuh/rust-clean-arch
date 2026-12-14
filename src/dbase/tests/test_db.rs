use migration::MigratorTrait;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use uuid::Uuid;

/// A fresh, migrated database for one test. Dropped by `TestDb::drop_db`.
pub(crate) struct TestDb {
    pub(crate) db: DatabaseConnection,
    admin: DatabaseConnection,
    name: String,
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
        let url = format!("{}/{name}", base.rsplit_once('/').expect("url has a db name").0);
        let db = crate::dbase::psql::connect(&url).await.expect("connect test db");
        migration::psql::Migrator::up(&db, None).await.expect("migrate test db");
        Some(Self { db, admin, name })
    }

    pub(crate) async fn drop_db(self) {
        let _ = self.db.close().await;
        let _ = self.admin.execute_unprepared(&format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", self.name)).await;
    }
}
