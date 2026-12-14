# Naming

| Thing | Rule | Example |
|---|---|---|
| Module folder | singular, snake_case | `user`, `todo` |
| Module parts | fixed names | `domain`, `usecases`, `repositories`, `services`, `apiv1`, `tests` |
| Repository / service file | `<what>_<technology>.rs` | `user_psql.rs`, `mailer_smtp.rs` |
| Repository type | `<Tech><Entity>Repository` | `PsqlUserRepository` |
| Repository trait | `<Entity>Repository` | `UserRepository` |
| Service type | technique name | `Argon2Hasher`, `SmtpMailer`, `JwtSigner` |
| Usecase file | verb_noun | `register.rs`, `change_password.rs` |
| Usecase type | VerbNoun | `RegisterUser`, `ChangePassword` |
| Usecase input | `<Usecase>Input` | `RegisterInput` |
| Request schema | `<Action>Req` | `RegisterReq` |
| Response schema | `<Thing>Resp` | `UserResp` |
| DB model | SeaORM file per table | `dbase/psql/models/user.rs` → `user::Model` |
| Error enum | `<Module>Error` | `UserError` |
| Event | past tense | `UserRegistered`, `EmailVerified` |
| Database short name | same word everywhere | `psql`, `mysql`, `redis` (`dbase/psql/`, `user_psql.rs`, `migration/src/psql/`) |
| Test file | `<subject>_test.rs`, in the unit's `tests/`, mirroring the source path | `tests/usecases/register_test.rs` |
