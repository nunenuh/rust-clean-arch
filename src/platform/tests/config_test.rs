use std::collections::HashMap;

use config::Environment;
use secrecy::ExposeSecret;

use crate::platform::Config;

fn env(vars: &[(&str, &str)]) -> Environment {
    let map: HashMap<String, String> = vars.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
    Environment::default().separator("__").source(Some(map))
}

#[test]
fn loads_required_values_and_defaults() {
    let config = Config::from_source(env(&[("PSQL_URL", "postgres://x"), ("JWT__SECRET", "s3cret")])).unwrap();

    assert_eq!(config.psql_url.expose_secret(), "postgres://x");
    assert_eq!(config.jwt.secret.expose_secret(), "s3cret");
    assert_eq!(config.jwt.access_ttl_minutes, 15);
    assert_eq!(config.http.port, 8080);
    assert_eq!(config.log.level, "info");
}

#[test]
fn nested_values_override_defaults() {
    let config =
        Config::from_source(env(&[("PSQL_URL", "postgres://x"), ("JWT__SECRET", "s"), ("HTTP__PORT", "9000")]))
            .unwrap();

    assert_eq!(config.http.port, 9000);
}

#[test]
fn missing_required_value_fails() {
    assert!(Config::from_source(env(&[("PSQL_URL", "postgres://x")])).is_err());
}

#[test]
fn secrets_are_not_printed() {
    let config =
        Config::from_source(env(&[("PSQL_URL", "postgres://user:pw@h/db"), ("JWT__SECRET", "s3cret")])).unwrap();
    let printed = format!("{config:?}");

    assert!(!printed.contains("s3cret"));
    assert!(!printed.contains("pw@"));
}
