# API

## Versioning

`http/router.rs` mounts every module under `/api/v1`. Module routers use relative paths.

```rust
Router::new()
    .route("/health", get(health::apiv1::check))
    .nest("/api/v1/users", user::apiv1::router())
    .nest("/api/v1/todos", todo::apiv1::router())
```

A breaking change adds `apiv2/` in the module and mounts `/api/v2/...`. `apiv1` keeps working.

## OpenAPI

- utoipa. Each module's `apiv1` exposes an `ApiDoc`; `http/openapi.rs` merges them.
- The merged spec is served at `/openapi.json`. A Swagger UI page can be added later.

```rust
#[derive(OpenApi)]
#[openapi(paths(handler::register, handler::me), components(schemas(RegisterReq, UserResp)))]
pub struct UserApiDoc;
```

## Auth

| Item | Rule |
|---|---|
| Access token | JWT, `JWT__ACCESS_TTL_MINUTES` (default 15), sent as `Authorization: Bearer` |
| Refresh token | 32 random bytes, stored as SHA-256, replaced on every use; replaying a spent one revokes every token from that login |
| Endpoints | `POST /api/v1/auth/login`, `/auth/refresh`, `/auth/logout` |
| Checking the token | `http/extractors/current_user.rs` → `Ctx`, through the shared `TokenVerifier` trait |
| Issuing tokens | the `auth` module, with `shared/services/jwt_hs256.rs` |
| Permissions | in the usecase, through domain policies |
| Rate limit | per client IP (IPv6: per /64) on `/auth/*` and `/users/register` (`http/middleware/rate_limit.rs`, `RATE_LIMIT__*`); 429 `RATE_LIMITED` with `Retry-After` |
| Session | every token since one login; ends after `JWT__SESSION_MAX_DAYS` (default 90) however often it refreshes |
| Logout | revokes the refresh tokens; the access token lives until it expires |
