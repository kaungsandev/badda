use std::str::FromStr;

use crate::core::error::AppError;
use crate::core::result::AppResult;

const TIMEZONE_REQUIRED_MESSAGE: &str = "Select your timezone.";
const TIMEZONE_UNKNOWN_MESSAGE: &str = "Select a valid timezone.";

/// The IANA timezone of one account (ADR 0025).
///
/// The bank uses this value to decide the local calendar day for interest and
/// loan charges. It is stored as the zone name (`Asia/Yangon`), never as an
/// offset, so daylight-saving changes remain correct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timezone(String);

impl Timezone {
    /// Validates a zone chosen during account creation.
    pub fn parse(raw: &str) -> AppResult<Self> {
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(AppError::validation("timezone", TIMEZONE_REQUIRED_MESSAGE));
        }

        chrono_tz::Tz::from_str(trimmed)
            .map_err(|_| AppError::validation("timezone", TIMEZONE_UNKNOWN_MESSAGE))?;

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
