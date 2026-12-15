use std::sync::Arc;

use async_trait::async_trait;

use super::repositories::user_memory::MemoryUserRepository;
use crate::modules::user::domain::{Email, Mailer, Password, PasswordHash, PasswordHasher, UserError};
use crate::modules::user::{UserState, build_with};
use crate::shared::tests::fakes::FixedClock;

/// Instant, readable "hash". The real `Argon2Hasher` has its own test.
pub(crate) struct FakeHasher;

#[async_trait]
impl PasswordHasher for FakeHasher {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, UserError> {
        Ok(PasswordHash::new(format!("fake${}", password.as_str())))
    }

    async fn verify(&self, password: &str, hash: &PasswordHash) -> Result<bool, UserError> {
        Ok(hash.as_str() == format!("fake${password}"))
    }
}

/// Keeps every mail it is asked to send: (to, subject).
#[derive(Default)]
pub(crate) struct FakeMailer {
    pub(crate) sent: std::sync::Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl Mailer for FakeMailer {
    async fn send(&self, to: &Email, subject: &str, _body: &str) -> Result<(), UserError> {
        self.sent.lock().unwrap().push((to.as_str().to_owned(), subject.to_owned()));
        Ok(())
    }
}

/// The module wired as in production, plus handles on its fakes.
pub(crate) struct World {
    pub(crate) state: UserState,
    pub(crate) users: Arc<MemoryUserRepository>,
    pub(crate) mailer: Arc<FakeMailer>,
}

pub(crate) fn world() -> World {
    let users = Arc::new(MemoryUserRepository::default());
    let mailer = Arc::new(FakeMailer::default());
    let state = build_with(users.clone(), Arc::new(FakeHasher), mailer.clone(), Arc::new(FixedClock::at(2026, 1, 1)));
    World { state, users, mailer }
}

/// The whole module, wired as in production but with in-memory storage.
pub(crate) fn state() -> UserState {
    world().state
}

/// Creates a stored admin and returns a context for them.
pub(crate) async fn stored_admin(state: &UserState, email: &str) -> crate::shared::domain::Ctx {
    use crate::modules::user::usecases::CreateAdminInput;
    use crate::shared::domain::Ctx;
    let input = CreateAdminInput { email: email.into(), password: "long-enough".into() };
    let admin = state.create_admin.execute(&Ctx::system(), input).await.unwrap();
    crate::shared::tests::fakes::admin_ctx(admin.id.0)
}
