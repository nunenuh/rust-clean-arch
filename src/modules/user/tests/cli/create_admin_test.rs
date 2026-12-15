use crate::modules::user::cli::{UserCommand, run};
use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;

fn command() -> UserCommand {
    UserCommand::CreateAdmin { email: "root@x.io".into() }
}

#[tokio::test]
async fn reads_the_password_from_stdin() {
    let out = run(&state(), command(), "long-enough\n".as_bytes()).await.unwrap();
    assert!(out.starts_with("admin created: root@x.io"), "{out}");
}

#[tokio::test]
async fn a_short_password_is_refused() {
    let err = run(&state(), command(), "short\n".as_bytes()).await.unwrap_err();
    assert_eq!(err, UserError::InvalidPassword);
}
