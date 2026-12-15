use chrono::Duration;

use crate::modules::auth::domain::AuthError;
use crate::modules::auth::tests::fakes::world;
use crate::modules::auth::usecases::{LoginInput, RefreshInput};
use crate::shared::domain::{Ctx, Role};

fn login(email: &str, password: &str) -> LoginInput {
    LoginInput { email: email.into(), password: password.into() }
}

fn refresh(token: &str) -> RefreshInput {
    RefreshInput { refresh_token: token.into() }
}

#[tokio::test]
async fn login_returns_access_and_refresh_tokens() {
    let w = world();
    let ann = w.users.add("ann@x.io", Role::Member);
    let s = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();
    assert_eq!(s.access_token, format!("access:{}:member", ann.id));
    assert_eq!((s.expires_in_seconds, s.refresh_token.as_str()), (900, "secret-1"));
}

#[tokio::test]
async fn wrong_password_and_unknown_email_look_the_same() {
    let w = world();
    w.users.add("ann@x.io", Role::Member);
    for (email, pw) in [("ann@x.io", "nope"), ("bob@x.io", "pw")] {
        let err = w.state.login.execute(&Ctx::system(), login(email, pw)).await.unwrap_err();
        assert_eq!(err, AuthError::InvalidCredentials);
    }
}

#[tokio::test]
async fn refresh_rotates_and_reads_the_current_role() {
    let w = world();
    let ann = w.users.add("ann@x.io", Role::Member);
    let first = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();

    w.users.add("ann@x.io", Role::Admin); // promoted (new id in the fake: use the old one below)
    w.users.accounts.lock().unwrap().get_mut("ann@x.io").unwrap().id = ann.id;

    let second = w.state.refresh.execute(&Ctx::system(), refresh(&first.refresh_token)).await.unwrap();
    assert_ne!(second.refresh_token, first.refresh_token);
    assert!(second.access_token.ends_with(":admin"));
}

#[tokio::test]
async fn reusing_a_spent_token_revokes_the_whole_family() {
    let w = world();
    w.users.add("ann@x.io", Role::Member);
    let first = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();
    let second = w.state.refresh.execute(&Ctx::system(), refresh(&first.refresh_token)).await.unwrap();

    // a thief replays the first token
    let err = w.state.refresh.execute(&Ctx::system(), refresh(&first.refresh_token)).await.unwrap_err();
    assert_eq!(err, AuthError::InvalidToken);
    // ... so the owner's newer token is dead too
    let err = w.state.refresh.execute(&Ctx::system(), refresh(&second.refresh_token)).await.unwrap_err();
    assert_eq!(err, AuthError::InvalidToken);
}

#[tokio::test]
async fn expired_or_unknown_tokens_are_invalid() {
    let w = world();
    w.users.add("ann@x.io", Role::Member);
    let s = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();
    assert_eq!(w.state.refresh.execute(&Ctx::system(), refresh("made-up")).await.unwrap_err(), AuthError::InvalidToken);

    w.clock.advance(Duration::days(31));
    let err = w.state.refresh.execute(&Ctx::system(), refresh(&s.refresh_token)).await.unwrap_err();
    assert_eq!(err, AuthError::InvalidToken);
}

#[tokio::test]
async fn a_removed_user_cannot_refresh() {
    let w = world();
    w.users.add("ann@x.io", Role::Member);
    let s = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();
    w.users.accounts.lock().unwrap().clear();
    let err = w.state.refresh.execute(&Ctx::system(), refresh(&s.refresh_token)).await.unwrap_err();
    assert_eq!(err, AuthError::InvalidToken);
}

#[tokio::test]
async fn logout_ends_the_session_and_unknown_tokens_are_fine() {
    let w = world();
    w.users.add("ann@x.io", Role::Member);
    let s = w.state.login.execute(&Ctx::system(), login("ann@x.io", "pw")).await.unwrap();

    w.state.logout.execute(&Ctx::system(), &s.refresh_token).await.unwrap();
    w.state.logout.execute(&Ctx::system(), "made-up").await.unwrap();
    let err = w.state.refresh.execute(&Ctx::system(), refresh(&s.refresh_token)).await.unwrap_err();
    assert_eq!(err, AuthError::InvalidToken);
}

#[tokio::test]
async fn purge_is_for_the_app_only() {
    use uuid::Uuid;

    use crate::shared::tests::fakes::member_ctx;

    let w = world();
    assert_eq!(w.state.purge.execute(&Ctx::system()).await, Ok(0));
    assert!(w.state.purge.execute(&member_ctx(Uuid::now_v7())).await.is_err());
}
