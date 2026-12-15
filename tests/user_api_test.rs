//! `user` module over HTTP: register, me, admin list and role change.

mod common;

use app::shared::domain::Role;
use axum::http::StatusCode;
use common::TestApp;
use serde_json::{Value, json};
use uuid::Uuid;

async fn register(app: &TestApp, email: &str) -> (StatusCode, Value) {
    app.call("POST", "/api/v1/users/register", None, Some(json!({"email": email, "password": "long-enough"}))).await
}

fn id_of(body: &Value) -> Uuid {
    body["data"]["id"].as_str().unwrap().parse().unwrap()
}

#[tokio::test]
async fn register_then_read_me() {
    let Some(app) = TestApp::spawn().await else { return };

    let (status, body) = register(&app, "Ann@Example.io").await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["email"], "ann@example.io");
    assert_eq!(body["data"]["role"], "member");
    assert!(body["data"].get("password_hash").is_none(), "never returned");

    let token = app.token_for(id_of(&body), Role::Member);
    let (status, me) = app.call("GET", "/api/v1/users/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["data"]["email"], "ann@example.io");

    let (status, body) = register(&app, "ANN@example.io").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "USER_EMAIL_TAKEN");

    app.cleanup().await;
}

#[tokio::test]
async fn register_validates_input() {
    let Some(app) = TestApp::spawn().await else { return };
    let (status, body) =
        app.call("POST", "/api/v1/users/register", None, Some(json!({"email": "nope", "password": "short"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_FAILED");
    assert!(body["error"]["details"]["email"].is_array() && body["error"]["details"]["password"].is_array());
    app.cleanup().await;
}

#[tokio::test]
async fn only_admins_manage_users() {
    let Some(app) = TestApp::spawn().await else { return };
    let (_, body) = register(&app, "member@x.io").await;
    let member_id = id_of(&body);
    let member = app.token_for(member_id, Role::Member);
    let admin = app.admin_token().await;

    let (status, body) = app.call("GET", "/api/v1/users", Some(&member), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "USER_NOT_ALLOWED");

    let (status, body) = app.call("GET", "/api/v1/users", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["pagination"]["total_item"], 2, "the member and the admin");

    let uri = format!("/api/v1/users/{member_id}/role");
    let (status, body) = app.call("PATCH", &uri, Some(&admin), Some(json!({"role": "admin"}))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["role"], "admin");

    let (status, _) = app.call("PATCH", &uri, Some(&admin), Some(json!({"role": "owner"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // a token that claims admin is not enough: the stored account must be one
    let forged = app.token_for(Uuid::now_v7(), Role::Admin);
    let (status, _) = app.call("GET", "/api/v1/users", Some(&forged), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    app.cleanup().await;
}
