use uuid::Uuid;

use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::Ctx;
use crate::shared::tests::fakes::member_ctx;

#[tokio::test]
async fn self_and_system_read_others_get_not_found() {
    let s = state();
    let input = RegisterInput { email: "a@x.io".into(), password: "long-enough".into() };
    let user = s.register.execute(&Ctx::system(), input).await.unwrap();

    assert!(s.get_user.execute(&Ctx::system(), user.id).await.is_ok());
    assert!(s.get_user.execute(&member_ctx(user.id.0), user.id).await.is_ok());
    let err = s.get_user.execute(&member_ctx(Uuid::now_v7()), user.id).await.unwrap_err();
    assert_eq!(err, UserError::NotFound);
}
