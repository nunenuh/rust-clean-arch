use crate::modules::user::domain::{Email, Password, PasswordHasher, User, UserError, UserMessage, UserRepository};
use crate::shared::domain::{Clock, Role};

/// Validate, check the email is free, hash, save. Used by `RegisterUser` and `CreateAdmin`.
///
/// Saves `user.registered` and the welcome-email job with the user, so neither is lost if the
/// process dies right after the commit.
pub(in crate::modules::user::usecases) async fn add_user(
    users: &dyn UserRepository,
    hasher: &dyn PasswordHasher,
    clock: &dyn Clock,
    email: &str,
    password: &str,
    role: Role,
) -> Result<User, UserError> {
    // 1. validate
    let email = Email::parse(email)?;
    let password = Password::parse(password)?;
    // 2. check (fast answer; the unique index still guards against races)
    if users.find_by_email(&email).await?.is_some() {
        return Err(UserError::EmailTaken);
    }
    // 3. decide: nothing beyond the checks above
    // 4. compute
    let hash = hasher.hash(&password).await?;
    // 5. write
    let user = User::new(email, hash, role, clock.now());
    let messages = [
        UserMessage::Registered { user_id: user.id, email: user.email.clone() },
        UserMessage::SendWelcomeEmail { user_id: user.id },
    ];
    users.insert(&user, &messages).await?;
    Ok(user)
}
