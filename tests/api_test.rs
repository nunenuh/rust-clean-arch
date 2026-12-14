//! Full HTTP flows through the real app and Postgres.

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn health_reports_database_up() {
    let Some(app) = TestApp::spawn().await else { return };
    let (status, body) = app.call("GET", "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["database"], "up");
    app.cleanup().await;
}

#[tokio::test]
async fn project_and_todo_flow() {
    let Some(app) = TestApp::spawn().await else { return };
    let me = app.token_for_new_user();

    let (status, body) = app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": "Home"}))).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["status"], 201);
    let project_id = body["data"]["id"].as_str().unwrap().to_owned();

    let (status, body) = app
        .call("POST", "/api/v1/todos", Some(&me), Some(json!({"project_id": project_id, "title": "Buy milk"})))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let todo_id = body["data"]["id"].as_str().unwrap().to_owned();

    let (status, body) = app.call("POST", &format!("/api/v1/todos/{todo_id}/start"), Some(&me), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["data"]["started_at"].is_string());

    let (status, body) = app.call("POST", &format!("/api/v1/todos/{todo_id}/done"), Some(&me), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["done"], true);

    let (status, body) = app.call("POST", &format!("/api/v1/todos/{todo_id}/done"), Some(&me), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "TODO_ALREADY_DONE");

    let (status, body) = app.call("GET", &format!("/api/v1/todos?project_id={project_id}"), Some(&me), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["pagination"]["total_item"], 1);

    let (status, _) = app.call("DELETE", &format!("/api/v1/projects/{project_id}"), Some(&me), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app.call("GET", &format!("/api/v1/todos/{todo_id}"), Some(&me), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "todos go with their project");

    app.cleanup().await;
}

#[tokio::test]
async fn other_users_cannot_see_my_data() {
    let Some(app) = TestApp::spawn().await else { return };
    let me = app.token_for_new_user();
    let stranger = app.token_for_new_user();

    let (_, body) = app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": "Private"}))).await;
    let project_id = body["data"]["id"].as_str().unwrap().to_owned();

    let (status, body) = app.call("GET", &format!("/api/v1/projects/{project_id}"), Some(&stranger), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "PROJECT_NOT_FOUND");

    let (status, body) =
        app.call("POST", "/api/v1/todos", Some(&stranger), Some(json!({"project_id": project_id, "title": "x"}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "TODO_PROJECT_NOT_FOUND");

    app.cleanup().await;
}

#[tokio::test]
async fn errors_use_the_envelope() {
    let Some(app) = TestApp::spawn().await else { return };
    let me = app.token_for_new_user();

    let (status, body) = app.call("GET", "/api/v1/projects", None, None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (StatusCode::UNAUTHORIZED, Some("UNAUTHORIZED")));

    let (status, body) = app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": ""}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_FAILED");
    assert!(body["error"]["details"]["name"].is_array());

    let (status, body) = app.call("GET", "/api/v1/projects/not-a-uuid", Some(&me), None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (StatusCode::BAD_REQUEST, Some("BAD_REQUEST")));

    // a page far past the end is an empty list, not a 500
    let (status, body) = app.call("GET", "/api/v1/projects?page=18446744073709551615", Some(&me), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], json!([]));

    // a PATCH description over 2000 chars is refused
    let long = "x".repeat(2001);
    let (_, created) = app.call("POST", "/api/v1/projects", Some(&me), Some(json!({"name": "p"}))).await;
    let path = format!("/api/v1/projects/{}", created["data"]["id"].as_str().unwrap());
    let (status, body) = app.call("PATCH", &path, Some(&me), Some(json!({"description": long}))).await;
    assert_eq!((status, body["error"]["code"].as_str()), (StatusCode::UNPROCESSABLE_ENTITY, Some("VALIDATION_FAILED")));

    let (status, body) = app.call("GET", "/nope", None, None).await;
    assert_eq!((status, body["error"]["code"].as_str()), (StatusCode::NOT_FOUND, Some("NOT_FOUND")));

    app.cleanup().await;
}

#[tokio::test]
async fn openapi_lists_every_module() {
    let Some(app) = TestApp::spawn().await else { return };
    let (status, body) = app.call("GET", "/openapi.json", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let paths = body["paths"].as_object().unwrap();
    for p in ["/health", "/api/v1/projects", "/api/v1/todos", "/api/v1/todos/{id}/done"] {
        assert!(paths.contains_key(p), "missing {p}");
    }
    app.cleanup().await;
}
