use axum::extract::Request;
use axum::http::HeaderName;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};

pub const REQUEST_ID_HEADER: &str = "x-request-id";

/// Longest client-sent request id kept.
const MAX_LEN: usize = 64;

/// Give every request an `x-request-id` (kept if the client sent a valid one).
pub fn set_request_id() -> SetRequestIdLayer<MakeRequestUuid> {
    SetRequestIdLayer::new(HeaderName::from_static(REQUEST_ID_HEADER), MakeRequestUuid)
}

/// Echo the request id back on the response.
pub fn propagate_request_id() -> PropagateRequestIdLayer {
    PropagateRequestIdLayer::new(HeaderName::from_static(REQUEST_ID_HEADER))
}

/// Drop a client-sent request id that is too long, has odd characters or is sent twice, so `set_request_id`
/// makes a new one. It ends up in logs; this keeps log lines short and free of injected text.
pub async fn drop_bad_request_id(mut req: Request) -> Request {
    let values = req.headers().get_all(REQUEST_ID_HEADER);
    let bad = values.iter().count() > 1 || values.iter().any(|v| !is_valid(v.as_bytes()));
    if bad {
        req.headers_mut().remove(REQUEST_ID_HEADER);
    }
    req
}

/// 1–64 of `A-Z a-z 0-9 - _ . :`.
pub fn is_valid(id: &[u8]) -> bool {
    (1..=MAX_LEN).contains(&id.len()) && id.iter().all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(b))
}
