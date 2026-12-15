# Security checklist

For every handler and usecase:

- [ ] Input goes through `ValidatedJson<T>` (format) and value objects (rules)
- [ ] Permission checked in the usecase via a policy, not only "is logged in"
- [ ] Rate limiting (`tower_governor`) on `/auth/*` and `/users/register`
- [ ] 500 errors return no details (`ApiError::internal`)
- [ ] CORS allows only the origins in `HTTP__CORS_ORIGINS` (no `*`); empty means same-origin only
- [ ] A client `x-request-id` is kept only if 1–64 of `A-Z a-z 0-9 - _ . :`; otherwise a new one is made
- [ ] Secrets are `SecretString`; never logged
- [ ] `JWT__SECRET` is 32+ random bytes; the app refuses shorter secrets and the `change-me` placeholder
- [ ] Tokens and reset links stored hashed
- [ ] Response schemas contain no secret fields
- [ ] SeaORM query builder only; no raw SQL built from strings
- [ ] Password reset / "email exists" answers don't reveal which emails exist
- [ ] Admin-only usecases check the **stored** role (`user/usecases/steps/require_admin.rs`), not only the token's
- [ ] Slow hashing is capped (one Argon2 hash per CPU core) so a burst can't exhaust memory

## Accepted risks in the reference code

| Risk | Why accepted | Fix when |
|---|---|---|
| `POST /users/register` answers 409 `USER_EMAIL_TAKEN`, and faster than a new sign-up, so it reveals which emails exist | a clear answer is worth more than hiding it in a reference app | email verification lands: answer 201 always, mail the owner |
| Two admins can demote each other and leave none | rare; `app user create-admin` recovers | admins become many |
| Login is limited per client network only, not per account: a botnet can try one account slowly from many IPs | a per-account limit needs care not to let attackers lock users out | before production: add a per-email limit with a short window |
| Two refreshes of one token at once (double submit) count as reuse and end the session | safer than allowing a grace window for replays | clients refresh from one place |
| The first login with an unknown email after start-up also builds the decoy hash (slower once) | one request per process | — |
| Someone can register the email meant for the first admin | create the first admin before the app is reachable (`guides/deploy.md`) | — |
