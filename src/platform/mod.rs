//! Runtime the app stands on: config, telemetry, shutdown. Imports nothing of ours.

pub mod config;
pub mod shutdown;
pub mod telemetry;

pub use config::Config;

/// Unit tests
#[cfg(test)]
mod tests;
