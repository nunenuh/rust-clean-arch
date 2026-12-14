use axum::http::StatusCode;
use axum::response::IntoResponse;
use http_body_util::BodyExt;
use serde_json::{Value, json};

use crate::http::response::Pagination;
use crate::http::{ApiError, Envelope};

async fn body(r: axum::response::Response) -> (StatusCode, Value) {
    let status = r.status();
    let bytes = r.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[test]
fn pagination_middle_page() {
    let p = Pagination::new(42, 2, 10);
    assert_eq!(
        p,
        Pagination {
            total_item: 42,
            total_page: 5,
            page_size: 10,
            curr_page: 2,
            prev_page: Some(1),
            next_page: Some(3),
            has_prev: true,
            has_next: true
        }
    );
}

#[test]
fn pagination_empty() {
    let p = Pagination::new(0, 1, 10);
    assert_eq!((p.total_page, p.has_prev, p.has_next), (0, false, false));
}

#[tokio::test]
async fn created_envelope_sets_status_201() {
    let (status, json) = body(Envelope::created(json!({"a": 1})).into_response()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json, json!({"status": 201, "message": "created", "data": {"a": 1}}));
}

#[tokio::test]
async fn done_envelope_has_null_data() {
    let (_, json) = body(Envelope::done("deleted").into_response()).await;
    assert_eq!(json["data"], Value::Null);
}

#[tokio::test]
async fn error_body_has_code_and_hides_internal_details() {
    let (status, json) = body(ApiError::internal("db password wrong").into_response()).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        json,
        json!({"status": 500, "message": "internal error", "error": {"code": "INTERNAL", "details": null}})
    );
}
