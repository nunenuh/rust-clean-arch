use crate::modules::user::domain::UserError;

/// A trimmed, lower-cased ASCII email with one `@` and a dotted domain. At most 254 characters.
///
/// Lower-casing makes `A@x.io` and `a@x.io` the same account. ASCII only, so look-alike Unicode
/// letters can't make two accounts that read the same.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    pub const MAX_LEN: usize = 254;

    pub fn parse(raw: &str) -> Result<Self, UserError> {
        let email = raw.trim().to_lowercase();
        let valid = email.chars().count() <= Self::MAX_LEN
            && email.chars().all(|c| c.is_ascii_graphic() && !matches!(c, '"' | '\\' | '<' | '>'))
            && match email.split_once('@') {
                Some((local, domain)) => {
                    !local.is_empty()
                        && !domain.contains('@')
                        && domain.contains('.')
                        && !domain.starts_with('.')
                        && !domain.ends_with('.')
                }
                None => false,
            };
        if valid { Ok(Self(email)) } else { Err(UserError::InvalidEmail) }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
