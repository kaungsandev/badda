use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};

use crate::core::error::AppError;
use crate::core::result::AppResult;

use crate::features::wallet::domain::{Wallet, WalletRepository};

/// SQLite implementation of `WalletRepository` (ADR 0015).
///
/// One connection, opened at boot, shared behind a mutex: the wallet is the only
/// writer of `wallet_balances`. No SQL exists outside this file and
/// `database.rs`.
pub struct SqliteWalletRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteWalletRepository {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    fn connection(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|error| {
            tracing::error!(%error, "wallet database lock is poisoned");
            AppError::StorageUnavailable
        })
    }
}

impl WalletRepository for SqliteWalletRepository {
    fn balance(&self, user_id: &str) -> AppResult<Wallet> {
        let connection = self.connection()?;

        let stored = connection
            .query_row(
                "SELECT balance FROM wallet_balances WHERE user_id = ?1",
                [user_id],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|error| {
                tracing::error!(%error, "wallet balance could not be read");
                AppError::StorageUnavailable
            })?;

        match stored {
            Some(balance) => to_wallet(balance),
            None => Ok(Wallet::empty()),
        }
    }

    fn credit(&self, user_id: &str, amount: u64) -> AppResult<Wallet> {
        let connection = self.connection()?;

        let amount = i64::try_from(amount).map_err(|error| {
            tracing::error!(%error, "wallet credit does not fit the database integer");
            AppError::StorageUnavailable
        })?;

        connection
            .execute(
                "INSERT INTO wallet_balances (user_id, balance) VALUES (?1, ?2)
                 ON CONFLICT(user_id) DO UPDATE SET balance = balance + excluded.balance",
                params![user_id, amount],
            )
            .map_err(|error| {
                tracing::error!(%error, "wallet credit could not be written");
                AppError::StorageUnavailable
            })?;

        let stored = connection
            .query_row(
                "SELECT balance FROM wallet_balances WHERE user_id = ?1",
                [user_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| {
                tracing::error!(%error, "credited wallet balance could not be read");
                AppError::StorageUnavailable
            })?;

        to_wallet(stored)
    }

    fn spend(&self, user_id: &str, amount: u64) -> AppResult<Wallet> {
        if amount == 0 {
            return self.balance(user_id);
        }

        let connection = self.connection()?;

        let amount = i64::try_from(amount).map_err(|error| {
            tracing::error!(%error, "wallet debit does not fit the database integer");
            AppError::StorageUnavailable
        })?;

        // Affordability is decided by the statement, never by a prior read. The
        // connection mutex serialises this update and the read that follows it.
        let changed = connection
            .execute(
                "UPDATE wallet_balances SET balance = balance - ?1
                 WHERE user_id = ?2 AND balance >= ?1",
                params![amount, user_id],
            )
            .map_err(|error| {
                tracing::error!(%error, "wallet debit could not be written");
                AppError::StorageUnavailable
            })?;

        if changed == 0 {
            return Err(AppError::WalletInsufficientFunds);
        }

        let stored = connection
            .query_row(
                "SELECT balance FROM wallet_balances WHERE user_id = ?1",
                [user_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| {
                tracing::error!(%error, "debited wallet balance could not be read");
                AppError::StorageUnavailable
            })?;

        to_wallet(stored)
    }
}

/// SQLite stores the balance as a signed integer; the domain only accepts a
/// non-negative value.
fn to_wallet(balance: i64) -> AppResult<Wallet> {
    u64::try_from(balance).map(Wallet::new).map_err(|error| {
        tracing::error!(%error, "stored wallet balance is not a non-negative integer");
        AppError::StorageUnavailable
    })
}
