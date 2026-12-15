//! rust-clean-arch: reference app for the rules in `specs/`.

pub mod cli;
pub mod dbase;
pub mod http;
pub mod modules;
pub mod platform;
pub mod shared;
pub mod startup;
pub mod worker;

use axum::Router;

use crate::platform::Config;

/// Build the whole HTTP app. Used by `main.rs` and by integration tests.
pub async fn build_app(config: Config) -> anyhow::Result<Router> {
    let (http, rate_limit) = (config.http.clone(), config.rate_limit.clone());
    let deps = startup::deps(config).await?;
    http::router::build(startup::build(&deps), &http, &rate_limit)
}

/// Unit tests
#[cfg(test)]
mod tests;
