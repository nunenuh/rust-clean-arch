use async_trait::async_trait;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthReport {
    pub database: Status,
}

impl HealthReport {
    pub fn is_healthy(&self) -> bool {
        self.database == Status::Up
    }
}

/// Can we reach the database?
#[async_trait]
pub trait DatabasePing: Send + Sync {
    async fn ping(&self) -> bool;
}
