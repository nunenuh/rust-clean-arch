use uuid::Uuid;

use crate::modules::user::domain::UserError;
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::CreateAdminInput;
use crate::shared::domain::{Ctx, Role};
use crate::shared::tests::fakes::member_ctx;

fn input() -> CreateAdminInput {
    CreateAdminInput { email: "root@x.io".into(), password: "long-enough".into() }
}

#[tokio::test]
async fn system_creates_an_admin() {
    let admin = state().create_admin.execute(&Ctx::system(), input()).await.unwrap();
    assert_eq!(admin.role, Role::Admin);
}

#[tokio::test]
async fn members_cannot_create_admins() {
    let err = state().create_admin.execute(&member_ctx(Uuid::now_v7()), input()).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
}
