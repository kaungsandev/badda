use crate::core::error::AppError;
use crate::core::result::AppResult;

/// A password is accepted from this length upwards.
pub const MIN_PASSWORD_LENGTH: usize = 8;

const PASSWORD_TOO_SHORT_MESSAGE: &str = "Use at least 8 characters.";

/// A plain-text password held only for the duration of one use case.
///
/// The length rule is counted in UTF-16 code units so the Rust side and the
/// start page (`String.length` in JavaScript) apply the same rule to the same
/// input. The value is hashed before it leaves the service; it is never
/// stored, logged or returned.
#[derive(Debug)]
pub struct Password(String);

impl Password {
    pub fn parse(raw: &str) -> AppResult<Self> {
        if raw.encode_utf16().count() < MIN_PASSWORD_LENGTH {
            return Err(AppError::validation("password", PASSWORD_TOO_SHORT_MESSAGE));
        }

        Ok(Self(raw.to_owned()))
    }

    pub fn secret(&self) -> &str {
        &self.0
    }
}
