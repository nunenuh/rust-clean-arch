use async_trait::async_trait;
use sea_orm::DatabaseConnection;

use super::domain::DatabasePing;

pub struct PsqlPing {
    db: DatabaseConnection,
}

impl PsqlPing {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl DatabasePing for PsqlPing {
    async fn ping(&self) -> bool {
        self.db.ping().await.is_ok()
    }
}
