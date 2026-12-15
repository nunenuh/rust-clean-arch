use uuid::Uuid;

use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::{Ctx, PageRequest};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

#[tokio::test]
async fn admins_list_everyone_members_cannot() {
    let s = state();
    for email in ["a@x.io", "b@x.io"] {
        let input = RegisterInput { email: email.into(), password: "long-enough".into() };
        s.register.execute(&Ctx::system(), input).await.unwrap();
    }
    let page = s.list.execute(&admin_ctx(Uuid::now_v7()), PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 2);
    let err = s.list.execute(&member_ctx(Uuid::now_v7()), PageRequest::default()).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
}
