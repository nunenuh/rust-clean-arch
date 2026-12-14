//! Tier: Basic. Reports whether the app and its database are up.

use std::sync::Arc;

use crate::shared::Deps;

pub mod apiv1;
pub mod domain;
mod repositories;
pub mod usecases;

/// Everything `health`'s inputs need, built once at startup.
#[derive(Clone)]
pub struct HealthState {
    pub check: Arc<usecases::CheckHealth>,
}

pub fn build(deps: &Deps) -> HealthState {
    let ping = Arc::new(repositories::PsqlPing::new(deps.psql.clone()));
    HealthState { check: Arc::new(usecases::CheckHealth::new(ping)) }
}

/// Unit tests
#[cfg(test)]
mod tests;
