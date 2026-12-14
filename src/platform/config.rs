use secrecy::SecretString;
use serde::Deserialize;

/// App settings, read once at startup from env vars (and `.env` if present).
///
/// Nested keys use `__`: `JWT__SECRET`, `HTTP__PORT`.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub psql_url: SecretString,
    pub jwt: JwtConfig,
    #[serde(default)]
    pub http: HttpConfig,
    #[serde(default)]
    pub log: LogConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: SecretString,
    #[serde(default = "default_access_ttl")]
    pub access_ttl_minutes: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HttpConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogConfig {
    #[serde(default = "default_level")]
    pub level: String,
    #[serde(default)]
    pub json: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self { host: default_host(), port: default_port() }
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self { level: default_level(), json: false }
    }
}

fn default_access_ttl() -> i64 {
    15
}
fn default_host() -> String {
    "127.0.0.1".into()
}
fn default_port() -> u16 {
    8080
}
fn default_level() -> String {
    "info".into()
}

impl Config {
    /// Load from `.env` (if present) and the process environment.
    pub fn load() -> Result<Self, config::ConfigError> {
        let _ = dotenvy::dotenv();
        Self::from_source(config::Environment::default().separator("__"))
    }

    /// Load from any `config` source. Used by `load` and by tests.
    pub fn from_source<S>(source: S) -> Result<Self, config::ConfigError>
    where
        S: config::Source + Send + Sync + 'static,
    {
        config::Config::builder().add_source(source).build()?.try_deserialize()
    }
}
