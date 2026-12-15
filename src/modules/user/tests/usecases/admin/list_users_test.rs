use uuid::Uuid;

use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::{state, stored_admin};
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::{Ctx, PageRequest};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

#[tokio::test]
async fn admins_list_everyone_members_cannot() {
    let s = state();
    let admin = stored_admin(&s, "root@x.io").await;
    let input = RegisterInput { email: "a@x.io".into(), password: "long-enough".into() };
    s.register.execute(&Ctx::system(), input).await.unwrap();

    let page = s.list.execute(&admin, PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 2);
    let err = s.list.execute(&member_ctx(Uuid::now_v7()), PageRequest::default()).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
}

#[tokio::test]
async fn an_admin_token_without_a_stored_admin_is_not_enough() {
    let err = state().list.execute(&admin_ctx(Uuid::now_v7()), PageRequest::default()).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
}
