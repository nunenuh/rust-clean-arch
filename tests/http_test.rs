//! Cross-cutting HTTP rules: 405, strict JSON, request ids, CORS, empty PATCH.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn wrong_method_gets_the_error_envelope() {
    let Some(app) = TestApp::spawn().await else { return };
    let (status, body) = app.call("PUT", "/api/v1/projects", Some(&app.token_for_new_user()), None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
    app.cleanup().await;
}

#[tokio::test]
async fn unknown_json_fields_are_refused() {
    let Some(app) = TestApp::spawn().await else { return };
    let me = app.token_for_new_user();
    let (status, body) =
        app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": "a", "owner_id": "x"}))).await;
    assert!(status.is_client_error(), "{status} {body}");
    assert!(body["error"]["code"].is_string());
    app.cleanup().await;
}

#[tokio::test]
async fn an_empty_patch_changes_nothing() {
    let Some(app) = TestApp::spawn().await else { return };
    let me = app.token_for_new_user();
    let (_, created) = app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": "a"}))).await;
    let id = created["data"]["id"].as_str().unwrap();

    let (status, patched) = app.call("PATCH", &format!("/api/v1/projects/{id}"), Some(&me), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["data"]["updated_at"], created["data"]["updated_at"]);
    app.cleanup().await;
}

#[tokio::test]
async fn a_bad_client_request_id_is_replaced_and_a_good_one_kept() {
    let Some(app) = TestApp::spawn().await else { return };
    let get = |id: &str| Request::get("/health").header("x-request-id", id).body(Body::empty()).unwrap();

    let res = app.send(get("abc-123")).await;
    assert_eq!(res.headers()["x-request-id"], "abc-123");

    let long = "x".repeat(65);
    for bad in [long.as_str(), "has space", "line\tbreak"] {
        let res = app.send(get(bad)).await;
        let echoed = res.headers()["x-request-id"].to_str().unwrap();
        assert_ne!(echoed, bad);
        assert_eq!(echoed.len(), 36, "a fresh uuid");
    }
    app.cleanup().await;
}

#[tokio::test]
async fn cors_allows_only_configured_origins() {
    let Some(app) = TestApp::spawn_with(&[("HTTP__CORS_ORIGINS", "https://app.example.com")]).await else { return };
    let preflight = |origin: &str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/projects")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .body(Body::empty())
            .unwrap()
    };
    let ok = app.send(preflight("https://app.example.com")).await;
    assert_eq!(ok.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "https://app.example.com");
    let other = app.send(preflight("https://evil.example.com")).await;
    assert!(other.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
    app.cleanup().await;
}

#[tokio::test]
async fn a_request_id_sent_twice_is_replaced() {
    let Some(app) = TestApp::spawn().await else { return };
    let req =
        Request::get("/health").header("x-request-id", "good").header("x-request-id", "bad id").body(Body::empty());
    let res = app.send(req.unwrap()).await;
    assert_eq!(res.headers()["x-request-id"].len(), 36, "a fresh uuid");
    app.cleanup().await;
}
