use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// Typed identifier of a player account (ADR 0007).
///
/// A newtype, never a naked `String` in a signature (D16). The value is a
/// UUID v4 in hyphenated form; parsing validates the shape so a corrupt row
/// surfaces as a storage error instead of travelling further.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(String);

impl UserId {
    /// Fresh identity for a new account. Never reused.
    pub fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// Restore an identifier read from storage.
    pub fn parse(raw: &str) -> AppResult<Self> {
        match Uuid::parse_str(raw) {
            Ok(uuid) => Ok(Self(uuid.to_string())),
            Err(_) => Err(AppError::StorageUnavailable),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
