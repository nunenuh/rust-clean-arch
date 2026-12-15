use uuid::Uuid;

use crate::modules::user::UserState;
use crate::modules::user::domain::{User, UserError, UserId};
use crate::modules::user::tests::fakes::{state, stored_admin};
use crate::modules::user::usecases::RegisterInput;
use crate::modules::user::usecases::admin::ChangeRoleInput;
use crate::shared::domain::{Ctx, PageRequest, Role};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

async fn member(s: &UserState, email: &str) -> User {
    let input = RegisterInput { email: email.into(), password: "long-enough".into() };
    s.register.execute(&Ctx::system(), input).await.unwrap()
}

#[tokio::test]
async fn admin_promotes_a_member() {
    let s = state();
    let admin = stored_admin(&s, "root@x.io").await;
    let m = member(&s, "m@x.io").await;

    let changed = s.change_role.execute(&admin, ChangeRoleInput { id: m.id, role: Role::Admin }).await.unwrap();
    assert_eq!((changed.role, changed.version), (Role::Admin, m.version + 1));
}

#[tokio::test]
async fn same_role_writes_nothing() {
    let s = state();
    let admin = stored_admin(&s, "root@x.io").await;
    let m = member(&s, "m@x.io").await;

    let same = s.change_role.execute(&admin, ChangeRoleInput { id: m.id, role: Role::Member }).await.unwrap();
    assert_eq!(same, m);
}

#[tokio::test]
async fn a_demoted_admin_loses_rights_before_the_token_expires() {
    let s = state();
    let boss = stored_admin(&s, "boss@x.io").await;
    let demoted = stored_admin(&s, "old@x.io").await;
    let demoted_id = UserId(demoted.user_id().unwrap());
    s.change_role.execute(&boss, ChangeRoleInput { id: demoted_id, role: Role::Member }).await.unwrap();

    // `demoted` still carries an admin token
    assert_eq!(s.list.execute(&demoted, PageRequest::default()).await.unwrap_err(), UserError::NotAllowed);
}

#[tokio::test]
async fn members_get_not_allowed_even_for_unknown_ids() {
    let input = ChangeRoleInput { id: UserId(Uuid::now_v7()), role: Role::Admin };
    let err = state().change_role.execute(&member_ctx(Uuid::now_v7()), input).await.unwrap_err();
    assert_eq!(err, UserError::NotAllowed);
    let err = state()
        .change_role
        .execute(&admin_ctx(Uuid::now_v7()), ChangeRoleInput { id: UserId(Uuid::now_v7()), role: Role::Admin })
        .await
        .unwrap_err();
    assert_eq!(err, UserError::NotAllowed, "admin token, but no stored admin");
}

#[tokio::test]
async fn unknown_user_is_not_found() {
    let s = state();
    let admin = stored_admin(&s, "root@x.io").await;
    let input = ChangeRoleInput { id: UserId(Uuid::now_v7()), role: Role::Admin };
    assert_eq!(s.change_role.execute(&admin, input).await.unwrap_err(), UserError::NotFound);
}
