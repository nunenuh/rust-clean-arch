use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::{CheckPasswordInput, RegisterInput};
use crate::shared::domain::Ctx;

fn check(email: &str, password: &str) -> CheckPasswordInput {
    CheckPasswordInput { email: email.into(), password: password.into() }
}

#[tokio::test]
async fn right_password_returns_the_user() {
    let s = state();
    let input = RegisterInput { email: "a@x.io".into(), password: "long-enough".into() };
    let user = s.register.execute(&Ctx::system(), input).await.unwrap();
    let found = s.check_password.execute(&Ctx::system(), check("A@x.io", "long-enough")).await.unwrap();
    assert_eq!(found.id, user.id);
}

#[tokio::test]
async fn wrong_password_unknown_and_malformed_email_look_the_same() {
    let s = state();
    let input = RegisterInput { email: "a@x.io".into(), password: "long-enough".into() };
    s.register.execute(&Ctx::system(), input).await.unwrap();
    for (email, password) in [("a@x.io", "wrong-pass"), ("nobody@x.io", "long-enough"), ("nope", "x")] {
        let err = s.check_password.execute(&Ctx::system(), check(email, password)).await.unwrap_err();
        assert_eq!(err, UserError::InvalidCredentials, "{email}");
    }
}
