use crate::core::result::AppResult;

use super::Wallet;

/// Persistence boundary of the wallet (repository pattern, ADR 0015).
///
/// Implemented by `infrastructure/sqlite_wallet_repository.rs`; the service
/// depends on this trait, never on SQLite.
pub trait WalletRepository: Send + Sync {
    /// The account's wallet. An account without a row answers an empty wallet.
    fn balance(&self, user_id: &str) -> AppResult<Wallet>;

    /// Adds `amount` and returns the updated wallet.
    fn credit(&self, user_id: &str, amount: u64) -> AppResult<Wallet>;

    /// Removes `amount` and returns the updated wallet. A short balance answers
    /// `wallet.insufficient_funds` (ADR 0016).
    fn spend(&self, user_id: &str, amount: u64) -> AppResult<Wallet>;
}
