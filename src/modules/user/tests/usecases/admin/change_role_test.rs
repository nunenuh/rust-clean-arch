use uuid::Uuid;

use crate::modules::user::domain::{UserError, UserId};
use crate::modules::user::tests::fakes::state;
use crate::modules::user::usecases::RegisterInput;
use crate::modules::user::usecases::admin::ChangeRoleInput;
use crate::shared::domain::{Ctx, Role};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

#[tokio::test]
async fn admin_promotes_a_member() {
    let s = state();
    let input = RegisterInput { email: "m@x.io".into(), password: "long-enough".into() };
    let member = s.register.execute(&Ctx::system(), input).await.unwrap();

    let changed = s
        .change_role
        .execute(&admin_ctx(Uuid::now_v7()), ChangeRoleInput { id: member.id, role: Role::Admin })
        .await
        .unwrap();
    assert_eq!((changed.role, changed.version), (Role::Admin, member.version + 1));
}

#[tokio::test]
async fn members_get_not_allowed_even_for_unknown_ids() {
    let input = ChangeRoleInput { id: UserId(Uuid::now_v7()), role: Role::Admin };
    let err = state().change_role.execute(&member_ctx(Uuid::now_v7()), input).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
}

#[tokio::test]
async fn unknown_user_is_not_found() {
    let input = ChangeRoleInput { id: UserId(Uuid::now_v7()), role: Role::Admin };
    let err = state().change_role.execute(&admin_ctx(Uuid::now_v7()), input).await.unwrap_err();
    assert_eq!(err, UserError::NotFound);
}
