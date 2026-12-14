# ADR 0015 Errors and response envelope

- **Status:** Accepted
- **Date:** 2026-12-15

## Decision
- One error enum per module; each module maps it to HTTP in its own `apiv1/errors.rs`.
- Error codes `<MODULE>_<WHAT>`, never renamed.
- Envelope `{status, message, data}`, lists add `pagination`, errors add `error {code, details}`.
- Offset pagination (`page`, `page_size`).

Details: `conventions/errors.md`, `conventions/responses.md`.
