use std::str::FromStr;

use chrono::{NaiveDate, Utc};
use chrono_tz::Tz;

use crate::core::error::AppError;
use crate::core::result::AppResult;

use crate::features::bank::domain::Clock;

/// Wall-clock implementation of the bank's `Clock` port (ADR 0025).
///
/// It reads the machine clock once and converts it to the account's IANA
/// timezone. No offset is stored anywhere, so daylight-saving boundaries stay
/// correct.
pub struct SystemClock;

impl SystemClock {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn today(&self, timezone: &str) -> AppResult<NaiveDate> {
        let zone = Tz::from_str(timezone).map_err(|error| {
            tracing::error!(%error, %timezone, "stored account timezone is not known");
            AppError::BankClockUnavailable
        })?;

        Ok(Utc::now().with_timezone(&zone).date_naive())
    }
}
