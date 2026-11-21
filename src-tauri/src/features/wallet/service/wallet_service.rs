use std::sync::Arc;

use crate::core::result::AppResult;

use crate::features::wallet::domain::{Wallet, WalletRepository};

/// Use cases of the wallet: read a balance, credit one and spend one
/// (ADR 0015, ADR 0016).
pub struct WalletService {
    repository: Arc<dyn WalletRepository>,
}

impl WalletService {
    pub fn new(repository: Arc<dyn WalletRepository>) -> Self {
        Self { repository }
    }

    /// The account's balance; `0` when it has never been credited.
    pub fn balance(&self, user_id: &str) -> AppResult<u64> {
        let wallet: Wallet = self.repository.balance(user_id)?;

        Ok(wallet.balance())
    }

    /// Adds `amount` and returns the new balance.
    pub fn credit(&self, user_id: &str, amount: u64) -> AppResult<u64> {
        let wallet: Wallet = self.repository.credit(user_id, amount)?;

        Ok(wallet.balance())
    }

    /// Removes `amount` and returns the new balance (ADR 0016).
    pub fn spend(&self, user_id: &str, amount: u64) -> AppResult<u64> {
        let wallet: Wallet = self.repository.spend(user_id, amount)?;

        Ok(wallet.balance())
    }
}
