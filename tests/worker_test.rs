//! Outbox → worker → other modules, through the real app and Postgres.

mod common;

use app::shared::domain::Role;
use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn registering_gives_the_user_an_inbox_once_the_worker_runs() {
    let Some(app) = TestApp::spawn().await else { return };
    let (status, body) = app
        .call("POST", "/api/v1/users/register", None, Some(json!({"email": "ann@x.io", "password": "long-enough"})))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = app.token_for(body["data"]["id"].as_str().unwrap().parse().unwrap(), Role::Member);

    // nothing yet: the event waits in the outbox
    let (_, projects) = app.call("GET", "/api/v1/projects", Some(&token), None).await;
    assert_eq!(projects["pagination"]["total_item"], 0);

    // `user.registered` (event) + `user.send_welcome_email` (job)
    assert_eq!(app.run_worker().await, 2);
    let (_, projects) = app.call("GET", "/api/v1/projects", Some(&token), None).await;
    assert_eq!(projects["pagination"]["total_item"], 1);
    assert_eq!(projects["data"][0]["name"], "Inbox");

    // delivered: a second run finds nothing
    assert_eq!(app.run_worker().await, 0);
    app.cleanup().await;
}
