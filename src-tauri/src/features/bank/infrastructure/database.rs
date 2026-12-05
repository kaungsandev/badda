use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// File name of the database inside the application data directory. It is the
/// same file every feature opens; the bank owns its own connection and tables
/// (ADR 0025).
const DATABASE_FILE_NAME: &str = "badda.sqlite3";

/// The three tables the bank owns (ADR 0025).
///
/// Created here with `IF NOT EXISTS`, like the wallet, inventory and skills
/// tables, so the shared migration registry's `PRAGMA user_version` is never
/// written. The partial unique index is the database-level guarantee that one
/// account never has two active loans.
const CREATE_BANK_TABLES: &str = "
CREATE TABLE IF NOT EXISTS bank_accounts (
  user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  regular_balance INTEGER NOT NULL DEFAULT 0 CHECK (regular_balance >= 0),
  last_accrual_day TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS bank_fixed_deposits (
  id TEXT PRIMARY KEY NOT NULL,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  plan_id TEXT NOT NULL,
  plan_label TEXT NOT NULL,
  principal INTEGER NOT NULL CHECK (principal > 0),
  value INTEGER NOT NULL CHECK (value >= 0),
  daily_rate_bps INTEGER NOT NULL CHECK (daily_rate_bps >= 0),
  duration_days INTEGER NOT NULL CHECK (duration_days > 0),
  start_day TEXT NOT NULL,
  maturity_day TEXT NOT NULL,
  last_applied_day TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('open', 'matured'))
);

CREATE INDEX IF NOT EXISTS bank_fixed_deposits_user
  ON bank_fixed_deposits(user_id);

CREATE TABLE IF NOT EXISTS bank_loans (
  id TEXT PRIMARY KEY NOT NULL,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  principal INTEGER NOT NULL CHECK (principal > 0),
  outstanding INTEGER NOT NULL CHECK (outstanding >= 0),
  daily_rate_bps INTEGER NOT NULL CHECK (daily_rate_bps >= 0),
  arrears INTEGER NOT NULL DEFAULT 0 CHECK (arrears >= 0),
  start_day TEXT NOT NULL,
  last_charge_day TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('active', 'repaid'))
);

CREATE UNIQUE INDEX IF NOT EXISTS bank_loans_one_active
  ON bank_loans(user_id) WHERE status = 'active';
";

/// Opens the shared database file and ensures the bank tables exist.
///
/// Called once at boot from `state()`, after `auth` has created the `users`
/// table and applied its migrations.
pub fn open(app_data_dir: &Path) -> AppResult<Connection> {
    fs::create_dir_all(app_data_dir).map_err(|error| {
        tracing::error!(%error, "application data directory could not be created");
        AppError::StorageUnavailable
    })?;

    let path = app_data_dir.join(DATABASE_FILE_NAME);

    let connection = Connection::open(&path).map_err(|error| {
        tracing::error!(%error, "bank database could not be opened");
        AppError::StorageUnavailable
    })?;

    connection.busy_timeout(Duration::from_secs(5)).map_err(|error| {
        tracing::error!(%error, "bank database busy timeout could not be set");
        AppError::StorageUnavailable
    })?;

    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| {
            tracing::error!(%error, "bank foreign keys could not be enabled");
            AppError::StorageUnavailable
        })?;

    connection
        .execute_batch(CREATE_BANK_TABLES)
        .map_err(|error| {
            tracing::error!(%error, "bank tables could not be created");
            AppError::StorageUnavailable
        })?;

    Ok(connection)
}
