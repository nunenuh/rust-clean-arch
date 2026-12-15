use chrono::Utc;
use uuid::Uuid;

use crate::modules::user::domain::{Email, PasswordHash, User, UserError, UserId, can_change_role, can_manage_users};
use crate::shared::domain::{Ctx, Role};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

fn user() -> User {
    User::new(Email::parse("a@b.io").unwrap(), PasswordHash::new("h".into()), Role::Member, Utc::now())
}

#[test]
fn admins_and_system_manage_users_members_do_not() {
    assert!(can_manage_users(&admin_ctx(Uuid::now_v7())).is_ok());
    assert!(can_manage_users(&Ctx::system()).is_ok());
    assert_eq!(can_manage_users(&member_ctx(Uuid::now_v7())), Err(UserError::NotAllowed));
}

#[test]
fn admin_cannot_change_own_role() {
    let mut me = user();
    me.id = UserId(Uuid::now_v7());
    assert_eq!(can_change_role(&admin_ctx(me.id.0), &me), Err(UserError::CannotChangeOwnRole));
    assert!(can_change_role(&admin_ctx(Uuid::now_v7()), &me).is_ok());
}
