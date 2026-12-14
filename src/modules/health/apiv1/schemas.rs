use serde::Serialize;
use utoipa::ToSchema;

use crate::modules::health::domain::{HealthReport, Status};

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResp {
    pub database: &'static str,
}

impl From<HealthReport> for HealthResp {
    fn from(r: HealthReport) -> Self {
        Self { database: status_str(r.database) }
    }
}

fn status_str(s: Status) -> &'static str {
    match s {
        Status::Up => "up",
        Status::Down => "down",
    }
}
