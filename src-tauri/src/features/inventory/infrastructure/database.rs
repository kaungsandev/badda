use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// File name of the database inside the application data directory. It is the
/// same file the `auth` feature created; each feature owns its connection and
/// its tables (ADR 0018).
const DATABASE_FILE_NAME: &str = "badda.sqlite3";

/// The inventory owns this one table (ADR 0018).
///
/// Created here, not by the `auth` migration registry, so `PRAGMA user_version`
/// is never written. `IF NOT EXISTS` keeps the call idempotent. The foreign key
/// makes account deletion remove every owned item with the account.
const CREATE_OWNED_ITEMS_TABLE: &str = "
CREATE TABLE IF NOT EXISTS owned_items (
  id TEXT PRIMARY KEY NOT NULL,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  product_id TEXT NOT NULL,
  remaining_cups INTEGER NOT NULL CHECK (remaining_cups >= 0),
  acquired_at TEXT NOT NULL
);
";

/// Opens the shared database file and ensures the inventory table exists.
///
/// Called once at boot from the feature's `state()` constructor, after `auth`
/// has opened the same file and created the `users` table.
pub fn open(app_data_dir: &Path) -> AppResult<Connection> {
    fs::create_dir_all(app_data_dir).map_err(|error| {
        tracing::error!(%error, "application data directory could not be created");
        AppError::StorageUnavailable
    })?;

    let path = app_data_dir.join(DATABASE_FILE_NAME);

    let connection = Connection::open(&path).map_err(|error| {
        tracing::error!(%error, "inventory database could not be opened");
        AppError::StorageUnavailable
    })?;

    connection.busy_timeout(Duration::from_secs(5)).map_err(|error| {
        tracing::error!(%error, "inventory database busy timeout could not be set");
        AppError::StorageUnavailable
    })?;

    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| {
            tracing::error!(%error, "inventory foreign keys could not be enabled");
            AppError::StorageUnavailable
        })?;

    connection
        .execute_batch(CREATE_OWNED_ITEMS_TABLE)
        .map_err(|error| {
            tracing::error!(%error, "inventory table could not be created");
            AppError::StorageUnavailable
        })?;

    Ok(connection)
}
