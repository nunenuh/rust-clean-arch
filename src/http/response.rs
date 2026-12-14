use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use crate::shared::domain::Page;

/// `{ status, message, data }` (specs/conventions/responses.md).
#[derive(Debug, Serialize, ToSchema)]
pub struct Envelope<T> {
    pub status: u16,
    pub message: String,
    pub data: T,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(data: T) -> Self {
        Self::with(StatusCode::OK, "success", data)
    }

    pub fn created(data: T) -> Self {
        Self::with(StatusCode::CREATED, "created", data)
    }

    pub fn with(status: StatusCode, message: impl Into<String>, data: T) -> Self {
        Self { status: status.as_u16(), message: message.into(), data }
    }
}

impl Envelope<()> {
    /// Success without data (`"data": null`), e.g. after a delete.
    pub fn done(message: impl Into<String>) -> Self {
        Self::with(StatusCode::OK, message, ())
    }
}

impl<T: Serialize> IntoResponse for Envelope<T> {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::OK);
        (status, Json(self)).into_response()
    }
}

/// `{ status, message, data: [..], pagination }`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ListEnvelope<T> {
    pub status: u16,
    pub message: String,
    pub data: Vec<T>,
    pub pagination: Pagination,
}

#[derive(Debug, Serialize, PartialEq, Eq, ToSchema)]
pub struct Pagination {
    pub total_item: u64,
    pub total_page: u64,
    pub page_size: u64,
    pub curr_page: u64,
    pub prev_page: Option<u64>,
    pub next_page: Option<u64>,
    pub has_prev: bool,
    pub has_next: bool,
}

impl Pagination {
    pub fn new(total_item: u64, curr_page: u64, page_size: u64) -> Self {
        let total_page = total_item.div_ceil(page_size.max(1));
        let has_prev = curr_page > 1;
        let has_next = curr_page < total_page;
        Self {
            total_item,
            total_page,
            page_size,
            curr_page,
            prev_page: has_prev.then(|| curr_page - 1),
            next_page: has_next.then(|| curr_page + 1),
            has_prev,
            has_next,
        }
    }
}

impl<T: Serialize> ListEnvelope<T> {
    /// Build from a domain page, converting each item.
    pub fn from_page<D>(page: Page<D>, f: impl FnMut(D) -> T) -> Self {
        let pagination = Pagination::new(page.total, page.request.page, page.request.page_size);
        Self {
            status: StatusCode::OK.as_u16(),
            message: "success".into(),
            data: page.items.into_iter().map(f).collect(),
            pagination,
        }
    }
}

impl<T: Serialize> IntoResponse for ListEnvelope<T> {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
