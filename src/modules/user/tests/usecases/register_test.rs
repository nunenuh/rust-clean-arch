use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::{Actor, Ctx, RequestId, Role};

fn anon() -> Ctx {
    Ctx::new(Actor::Anonymous, RequestId("test".into()))
}

fn input(email: &str, password: &str) -> RegisterInput {
    RegisterInput { email: email.into(), password: password.into() }
}

#[tokio::test]
async fn registers_a_member_with_a_hashed_password() {
    let user = state().register.execute(&anon(), input("Ann@X.io", "long-enough")).await.unwrap();
    assert_eq!((user.email.as_str(), user.role), ("ann@x.io", Role::Member));
    assert_eq!(user.password_hash.as_str(), "fake$long-enough");
}

#[tokio::test]
async fn email_is_unique_ignoring_case() {
    let s = state();
    s.register.execute(&anon(), input("ann@x.io", "long-enough")).await.unwrap();
    let again = s.register.execute(&anon(), input("ANN@x.io", "long-enough")).await;
    assert_eq!(again.unwrap_err(), UserError::EmailTaken);
}

#[tokio::test]
async fn rejects_bad_email_and_short_password() {
    let s = state();
    assert_eq!(s.register.execute(&anon(), input("nope", "long-enough")).await.unwrap_err(), UserError::InvalidEmail);
    assert_eq!(s.register.execute(&anon(), input("a@x.io", "short")).await.unwrap_err(), UserError::InvalidPassword);
}

#[tokio::test]
async fn saves_the_registered_event_and_welcome_job_with_the_user() {
    use crate::modules::user::domain::UserMessage;
    use crate::modules::user::tests::fakes::world;

    let w = world();
    let user = w.state.register.execute(&anon(), input("ann@x.io", "long-enough")).await.unwrap();
    assert_eq!(
        *w.users.messages.lock().unwrap(),
        [
            UserMessage::Registered { user_id: user.id, email: user.email.clone() },
            UserMessage::SendWelcomeEmail { user_id: user.id },
        ]
    );
}
