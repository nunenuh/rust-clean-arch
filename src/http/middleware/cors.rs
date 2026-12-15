use std::time::Duration;

use anyhow::{Context, bail};
use axum::http::{HeaderName, HeaderValue, Method, header};
use tower_http::cors::{AllowOrigin, CorsLayer};

use super::REQUEST_ID_HEADER;

/// CORS for the browser origins in `HTTP__CORS_ORIGINS` (comma-separated, exact matches).
/// Empty: no origin is allowed, so only same-origin browser calls work. `*` is refused:
/// list each origin instead.
pub fn cors(origins: &str) -> anyhow::Result<CorsLayer> {
    let mut allowed = Vec::new();
    for origin in origins.split(',').map(str::trim).filter(|o| !o.is_empty()) {
        if origin == "*" {
            bail!("HTTP__CORS_ORIGINS must list origins; `*` is not allowed");
        }
        let host = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"));
        if host.is_none_or(|h| h.is_empty() || h.contains('/')) {
            bail!("HTTP__CORS_ORIGINS: `{origin}` must look like https://app.example.com (no path, no trailing /)");
        }
        allowed.push(HeaderValue::from_str(origin).with_context(|| format!("HTTP__CORS_ORIGINS: `{origin}`"))?);
    }
    let request_id = HeaderName::from_static(REQUEST_ID_HEADER);
    Ok(CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed))
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, request_id.clone()])
        .expose_headers([request_id])
        .max_age(Duration::from_secs(3600)))
}
