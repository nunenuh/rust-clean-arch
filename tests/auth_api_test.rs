//! `auth` over HTTP: login, refresh rotation and reuse, logout, rate limit.

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::{Value, json};

async fn register_and_login(app: &TestApp) -> Value {
    let creds = json!({"email": "ann@x.io", "password": "long-enough"});
    let (status, _) = app.call("POST", "/api/v1/users/register", None, Some(creds.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, body) = app.call("POST", "/api/v1/auth/login", None, Some(creds)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["data"].clone()
}

async fn refresh(app: &TestApp, token: &Value) -> (StatusCode, Value) {
    app.call("POST", "/api/v1/auth/refresh", None, Some(json!({"refresh_token": token}))).await
}

#[tokio::test]
async fn login_refresh_reuse_and_logout() {
    // more calls than the default burst: lift the limit so this test checks only sessions
    let Some(app) = TestApp::spawn_with(&[("RATE_LIMIT__BURST", "100")]).await else { return };
    let first = register_and_login(&app).await;
    assert_eq!(first["token_type"], "Bearer");
    assert_eq!(first["expires_in"], 900);

    // the access token works on protected routes
    let access = first["access_token"].as_str().unwrap();
    let (status, me) = app.call("GET", "/api/v1/users/me", Some(access), None).await;
    assert_eq!((status, me["data"]["email"].as_str()), (StatusCode::OK, Some("ann@x.io")));

    // refresh rotates
    let (status, body) = refresh(&app, &first["refresh_token"]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let second = body["data"].clone();
    assert_ne!(second["refresh_token"], first["refresh_token"]);

    // replaying the spent token kills the family, including the newest token
    let (status, body) = refresh(&app, &first["refresh_token"]).await;
    assert_eq!((status, body["error"]["code"].as_str()), (StatusCode::UNAUTHORIZED, Some("AUTH_INVALID_TOKEN")));
    let (status, _) = refresh(&app, &second["refresh_token"]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // a new login, then logout ends it
    let (_, body) = app
        .call("POST", "/api/v1/auth/login", None, Some(json!({"email": "ann@x.io", "password": "long-enough"})))
        .await;
    let third = body["data"].clone();
    let (status, _) =
        app.call("POST", "/api/v1/auth/logout", None, Some(json!({"refresh_token": third["refresh_token"]}))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = refresh(&app, &third["refresh_token"]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    app.cleanup().await;
}

#[tokio::test]
async fn wrong_password_and_unknown_email_get_the_same_answer() {
    let Some(app) = TestApp::spawn().await else { return };
    register_and_login(&app).await;
    let wrong =
        app.call("POST", "/api/v1/auth/login", None, Some(json!({"email": "ann@x.io", "password": "nope"}))).await;
    let unknown = app
        .call("POST", "/api/v1/auth/login", None, Some(json!({"email": "bob@x.io", "password": "long-enough"})))
        .await;
    assert_eq!(wrong.0, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong, unknown);
    assert_eq!(wrong.1["error"]["code"], "AUTH_INVALID_CREDENTIALS");
    app.cleanup().await;
}

#[tokio::test]
async fn login_is_rate_limited_per_ip() {
    let Some(app) = TestApp::spawn_with(&[("RATE_LIMIT__BURST", "3"), ("RATE_LIMIT__REFILL_SECONDS", "60")]).await
    else {
        return;
    };
    let creds = json!({"email": "nobody@x.io", "password": "whatever"});
    for _ in 0..3 {
        let (status, _) = app.call("POST", "/api/v1/auth/login", None, Some(creds.clone())).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, body) = app.call("POST", "/api/v1/auth/login", None, Some(creds)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "RATE_LIMITED");

    // routes outside the limited group are not affected
    let (status, _) = app.call("GET", "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    app.cleanup().await;
}
