# Responses

## Envelope

Single item:
```json
{ "status": 200, "message": "success", "data": { "id": "0190...", "email": "a@b.c" } }
```

List:
```json
{ "status": 200, "message": "success", "data": [ ... ],
  "pagination": { "total_item": 42, "total_page": 5, "page_size": 10, "curr_page": 1,
                  "prev_page": null, "next_page": 2, "has_prev": false, "has_next": true } }
```

Error:
```json
{ "status": 409, "message": "email already taken",
  "error": { "code": "USER_EMAIL_TAKEN", "details": null } }
```

Validation error (422): `details` lists the fields:
```json
{ "status": 422, "message": "validation failed",
  "error": { "code": "VALIDATION_FAILED", "details": { "email": ["invalid email"] } } }
```

Types live in `http/response.rs`: `Envelope<T>`, `ListEnvelope<T>`, and the error body in `http/error.rs`.

## Pagination

- Offset based: `?page=1&page_size=10`. Default `page_size` 10, max 100. `page` is capped at 1,000,000 so the offset can't overflow; a page past the data is an empty list.
- Domain side: `shared/domain/pagination.rs` → `PageRequest { page, page_size }`, `Page<T> { items, total }`.
- `http/response.rs` turns `Page<T>` into `ListEnvelope<T>` with the pagination block.
- Cursor pagination only for very large tables, added when needed.

## Rules

- Response schemas never contain secrets (`UserResp` has no `password_hash` field).
- `status` in the body matches the HTTP status code.
