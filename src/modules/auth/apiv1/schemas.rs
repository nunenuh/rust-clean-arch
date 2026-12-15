use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::modules::auth::domain::Session;
use crate::modules::auth::usecases::LoginInput;

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginReq {
    #[validate(length(min = 1, max = 254))]
    pub email: String,
    #[validate(length(min = 1, max = 128))]
    #[schema(format = Password)]
    pub password: String,
}

impl From<LoginReq> for LoginInput {
    fn from(r: LoginReq) -> Self {
        Self { email: r.email, password: r.password }
    }
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RefreshReq {
    #[validate(length(min = 1, max = 128))]
    pub refresh_token: String,
}

/// `Authorization: Bearer <access_token>` on every other call; keep `refresh_token` secret.
#[derive(Serialize, ToSchema)]
pub struct SessionResp {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub refresh_token: String,
}

impl From<Session> for SessionResp {
    fn from(s: Session) -> Self {
        Self {
            access_token: s.access_token,
            token_type: "Bearer",
            expires_in: s.expires_in_seconds,
            refresh_token: s.refresh_token,
        }
    }
}
