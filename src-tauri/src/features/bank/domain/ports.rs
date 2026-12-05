use chrono::NaiveDate;

use crate::core::result::AppResult;

use super::BankSnapshot;

/// Persistence boundary of the bank (repository pattern, ADR 0025).
///
/// Implemented by `infrastructure/sqlite_bank_repository.rs`. The service
/// depends on this trait, never on SQLite. `save` writes the account, every
/// deposit and the active loan in one transaction, so a partial day cannot be
/// persisted.
pub trait BankRepository: Send + Sync {
    /// Creates the empty account for `today` when the player has none yet.
    fn ensure_account(&self, user_id: &str, today: NaiveDate) -> AppResult<()>;

    /// The whole bank state of one account.
    fn load(&self, user_id: &str) -> AppResult<BankSnapshot>;

    /// Persists the whole bank state of one account in one transaction.
    fn save(&self, user_id: &str, snapshot: &BankSnapshot) -> AppResult<()>;
}

/// Clock boundary of the bank (ADR 0025).
///
/// The domain receives a `NaiveDate`; this port is the only place that reads
/// the machine clock and converts it with the account's IANA timezone.
pub trait Clock: Send + Sync {
    fn today(&self, timezone: &str) -> AppResult<NaiveDate>;
}
