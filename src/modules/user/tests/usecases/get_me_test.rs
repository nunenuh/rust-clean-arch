use uuid::Uuid;

use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::Ctx;
use crate::shared::tests::fakes::member_ctx;

#[tokio::test]
async fn returns_my_account() {
    let s = state();
    let input = RegisterInput { email: "me@x.io".into(), password: "long-enough".into() };
    let me = s.register.execute(&Ctx::system(), input).await.unwrap();
    assert_eq!(s.get_me.execute(&member_ctx(me.id.0)).await.unwrap().id, me.id);
}

#[tokio::test]
async fn unknown_user_is_not_found_and_system_has_no_account() {
    let s = state();
    assert_eq!(s.get_me.execute(&member_ctx(Uuid::now_v7())).await.unwrap_err(), UserError::NotFound);
    assert_eq!(s.get_me.execute(&Ctx::system()).await.unwrap_err(), UserError::NotAllowed);
}
