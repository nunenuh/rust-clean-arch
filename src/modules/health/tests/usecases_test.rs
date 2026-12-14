use std::sync::Arc;

use async_trait::async_trait;

use crate::modules::health::domain::{DatabasePing, Status};
use crate::modules::health::usecases::CheckHealth;
use crate::shared::domain::Ctx;

struct FakePing(bool);

#[async_trait]
impl DatabasePing for FakePing {
    async fn ping(&self) -> bool {
        self.0
    }
}

#[tokio::test]
async fn reports_up_when_database_answers() {
    let report = CheckHealth::new(Arc::new(FakePing(true))).execute(&Ctx::system()).await;
    assert_eq!(report.database, Status::Up);
    assert!(report.is_healthy());
}

#[tokio::test]
async fn reports_down_when_database_does_not_answer() {
    let report = CheckHealth::new(Arc::new(FakePing(false))).execute(&Ctx::system()).await;
    assert_eq!(report.database, Status::Down);
    assert!(!report.is_healthy());
}
