use uuid::Uuid;

use crate::shared::domain::{Actor, Ctx, RequestId, Role};
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

#[test]
fn user_id_is_known_for_users_only() {
    let id = Uuid::now_v7();
    assert_eq!(member_ctx(id).user_id(), Some(id));
    assert_eq!(Ctx::system().user_id(), None);
    assert_eq!(Ctx::new(Actor::Anonymous, RequestId("r".into())).user_id(), None);
}

#[test]
fn admin_and_system_are_admins_members_are_not() {
    assert!(admin_ctx(Uuid::now_v7()).is_admin());
    assert!(Ctx::system().is_admin());
    assert!(!member_ctx(Uuid::now_v7()).is_admin());
    let agent = Ctx::new(Actor::Agent { id: Uuid::now_v7(), role: Role::Member }, RequestId("r".into()));
    assert!(!agent.is_admin());
}

#[test]
fn role_text_round_trips() {
    for role in [Role::Member, Role::Admin] {
        assert_eq!(Role::parse(role.as_str()), Some(role));
    }
    assert_eq!(Role::parse("root"), None);
}
