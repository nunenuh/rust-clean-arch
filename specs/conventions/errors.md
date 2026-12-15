# Errors

## Shape

- One `thiserror` enum per module in `domain/errors.rs`: `UserError`, `TodoError`.
- Variants describe **business meaning**, never HTTP: `NotFound`, `EmailTaken`, `AlreadyDone`.
- A `Conflict` variant (409 `<MODULE>_CONFLICT`) when the module has editable entities: someone saved first (see `specs/data/dbase.md`, Concurrent edits).
- One `Unavailable` (or `Internal`) variant for "infrastructure failed". Repositories map SeaORM/Redis errors to it.

```rust
#[derive(thiserror::Error, Debug)]
pub enum UserError {
    #[error("user not found")]       NotFound,
    #[error("email already taken")]  EmailTaken,
    #[error("storage unavailable")]  Unavailable,
}
```

## Mapping to HTTP: owned by the module

Each module maps its own errors in `apiv1/errors.rs`. `http/` never changes when a module is added.

```rust
// modules/user/apiv1/errors.rs
impl From<UserError> for ApiError {
    fn from(e: UserError) -> Self {
        match e {
            UserError::NotFound    => ApiError::new(404, "USER_NOT_FOUND", e),
            UserError::EmailTaken  => ApiError::new(409, "USER_EMAIL_TAKEN", e),
            UserError::Unavailable => ApiError::internal(e),
        }
    }
}
```

`ApiError` and its `IntoResponse` live in `http/error.rs`.

## Error codes

- Format: `<MODULE>_<WHAT>` in SCREAMING_SNAKE_CASE: `USER_NOT_FOUND`, `TODO_ALREADY_DONE`.
- Codes are part of the API contract. Never rename one; add a new one.
- Generic codes from `http/`: `VALIDATION_FAILED` (422), `BAD_REQUEST` (400, bad JSON syntax, path or query), `UNSUPPORTED_MEDIA_TYPE` (415), `NOT_FOUND` (404), `METHOD_NOT_ALLOWED` (405), `UNAUTHORIZED` (401), `FORBIDDEN` (403), `RATE_LIMITED` (429), `INTERNAL` (500).

## Rules

- `ApiError::internal` logs the real error and returns only `"internal error"` to the client.
- Handlers never `match` errors. They use `?`.
- Other inputs map errors their own way (CLI exit code, MCP error) from the same module enum.
