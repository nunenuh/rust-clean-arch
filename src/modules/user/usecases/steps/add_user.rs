use crate::modules::user::domain::{Email, Password, PasswordHasher, User, UserError, UserRepository};
use crate::shared::domain::{Clock, Role};

/// Validate, check the email is free, hash, save. Used by `RegisterUser` and `CreateAdmin`.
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
    users.insert(&user).await?;
    Ok(user)
}
