use chrono::Utc;
use uuid::Uuid;

use crate::modules::project::domain::{Project, ProjectError, ProjectName, ProjectPatch, can_access};
use crate::shared::domain::Ctx;
use crate::shared::tests::fakes::{admin_ctx, member_ctx};

fn project(owner: Uuid) -> Project {
    Project::new(owner, ProjectName::parse("p").unwrap(), None, Utc::now())
}

#[test]
fn name_is_trimmed() {
    assert_eq!(ProjectName::parse("  Home  ").unwrap().as_str(), "Home");
}

#[test]
fn empty_or_too_long_name_is_rejected() {
    assert_eq!(ProjectName::parse("   "), Err(ProjectError::InvalidName));
    assert_eq!(ProjectName::parse(&"x".repeat(201)), Err(ProjectError::InvalidName));
    assert!(ProjectName::parse(&"x".repeat(200)).is_ok());
}

#[test]
fn owner_admin_and_system_can_access_others_cannot() {
    let owner = Uuid::now_v7();
    let p = project(owner);
    assert!(can_access(&member_ctx(owner), &p).is_ok());
    assert!(can_access(&admin_ctx(Uuid::now_v7()), &p).is_ok());
    assert!(can_access(&Ctx::system(), &p).is_ok());
    assert_eq!(can_access(&member_ctx(Uuid::now_v7()), &p), Err(ProjectError::NotFound));
}

#[test]
fn patch_changes_only_given_fields_and_can_clear_description() {
    let mut p = project(Uuid::now_v7());
    p.description = Some("d".into());
    let later = p.updated_at + chrono::Duration::minutes(1);

    p.apply(ProjectPatch { name: Some(ProjectName::parse("new").unwrap()), description: None }, later);
    assert_eq!((p.name.as_str(), p.description.as_deref()), ("new", Some("d")));

    p.apply(ProjectPatch { name: None, description: Some(None) }, later);
    assert_eq!(p.description, None);
    assert_eq!(p.updated_at, later);
}
