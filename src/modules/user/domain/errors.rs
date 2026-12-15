#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum UserError {
    #[error("user not found")]
    NotFound,
    #[error("email already taken")]
    EmailTaken,
    #[error("email is not valid")]
    InvalidEmail,
    #[error("password must be 8 to 128 characters")]
    InvalidPassword,
    #[error("wrong email or password")]
    InvalidCredentials,
    #[error("you are not allowed to do this")]
    NotAllowed,
    #[error("you cannot change your own role")]
    CannotChangeOwnRole,
    #[error("user was changed by someone else; reload and try again")]
    Conflict,
    #[error("storage unavailable")]
    Unavailable,
}
