# Security checklist

For every handler and usecase:

- [ ] Input goes through `ValidatedJson<T>` (format) and value objects (rules)
- [ ] Permission checked in the usecase via a policy, not only "is logged in"
- [ ] Rate limiting (`tower_governor`) on `/auth/*` and `/users/register`
- [ ] 500 errors return no details (`ApiError::internal`)
- [ ] Secrets are `SecretString`; never logged
- [ ] `JWT__SECRET` is 32+ random bytes; the app refuses shorter secrets and the `change-me` placeholder
- [ ] Tokens and reset links stored hashed
- [ ] Response schemas contain no secret fields
- [ ] SeaORM query builder only; no raw SQL built from strings
- [ ] Password reset / "email exists" answers don't reveal which emails exist
