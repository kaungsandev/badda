use crate::core::error::AppError;
use crate::core::result::AppResult;

const USERNAME_REQUIRED_MESSAGE: &str = "Enter your username.";

/// Display name of an account, stored trimmed.
///
/// Uniqueness is enforced by the database constraint, not by this type: the
/// value object only guarantees a non-empty label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Username(String);

impl Username {
    pub fn parse(raw: &str) -> AppResult<Self> {
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(AppError::validation("username", USERNAME_REQUIRED_MESSAGE));
        }

        Ok(Self(trimmed.to_owned()))
    }

    /// Rebuild the value from storage without re-applying the input rule.
    pub fn restore(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
