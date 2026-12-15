use uuid::Uuid;

use crate::modules::user::domain::{UserError, UserId};
use crate::modules::user::tests::fakes::world;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::Ctx;
use crate::shared::tests::fakes::member_ctx;

#[tokio::test]
async fn mails_the_new_user() {
    let w = world();
    let input = RegisterInput { email: "ann@x.io".into(), password: "long-enough".into() };
    let user = w.state.register.execute(&Ctx::system(), input).await.unwrap();

    w.state.send_welcome_email.execute(&Ctx::system(), user.id).await.unwrap();
    assert_eq!(*w.mailer.sent.lock().unwrap(), [("ann@x.io".to_owned(), "Welcome".to_owned())]);
}

#[tokio::test]
async fn a_user_gone_since_gets_nothing_and_users_cannot_trigger_it() {
    let w = world();
    w.state.send_welcome_email.execute(&Ctx::system(), UserId(Uuid::now_v7())).await.unwrap();
    assert!(w.mailer.sent.lock().unwrap().is_empty());

    let err = w.state.send_welcome_email.execute(&member_ctx(Uuid::now_v7()), UserId(Uuid::now_v7())).await;
    assert_eq!(err, Err(UserError::NotAllowed));
}
