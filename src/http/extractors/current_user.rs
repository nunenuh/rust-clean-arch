use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use crate::http::ApiError;
use crate::http::middleware::REQUEST_ID_HEADER;
use crate::shared::domain::{Actor, AuthError, Ctx, RequestId, TokenVerifier};

/// A logged-in caller. Checks the Bearer token and builds the usecase `Ctx`.
///
/// Only checks *who* is calling. *What* they may do is decided by the usecase's policy.
pub struct CurrentUser(pub Ctx);

impl<S> FromRequestParts<S> for CurrentUser
where
    Arc<dyn TokenVerifier>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AuthError::MissingToken)?;
        let verifier = Arc::<dyn TokenVerifier>::from_ref(state);
        let actor = verifier.verify(token)?;
        Ok(Self(Ctx::new(actor, request_id(parts))))
    }
}

/// An anonymous caller, for public routes.
pub struct PublicCtx(pub Ctx);

impl<S: Send + Sync> FromRequestParts<S> for PublicCtx {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(Ctx::new(Actor::Anonymous, request_id(parts))))
    }
}

fn request_id(parts: &Parts) -> RequestId {
    parts
        .headers
        .get(REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .map_or_else(RequestId::generate, |s| RequestId(s.to_owned()))
}
