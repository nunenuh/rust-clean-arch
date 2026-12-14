use tracing_subscriber::{EnvFilter, fmt};

use super::config::LogConfig;

/// Set up logging once at startup. `RUST_LOG` overrides `log.level`.
pub fn init(config: &LogConfig) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&config.level));
    let builder = fmt().with_env_filter(filter).with_target(false);
    let result = if config.json { builder.json().try_init() } else { builder.try_init() };
    // A second init (tests) is not an error worth failing on.
    let _ = result;
}
