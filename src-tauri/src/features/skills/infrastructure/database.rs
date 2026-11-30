use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// File name of the database inside the application data directory. It is the
/// same file every feature opens; each feature owns its connection and tables.
const DATABASE_FILE_NAME: &str = "badda.sqlite3";

/// The skills feature owns this one table.
///
/// Created here with `IF NOT EXISTS`, like the wallet and inventory tables, so
/// the shared migration registry's `PRAGMA user_version` is never written.
/// A pending level always carries its start time, and never lags the owned
/// level. The foreign key removes progress when the account is deleted.
const CREATE_SKILL_PROGRESS_TABLE: &str = "
CREATE TABLE IF NOT EXISTS skill_progress (
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  skill_id TEXT NOT NULL,
  level INTEGER NOT NULL DEFAULT 0 CHECK (level >= 0),
  pending_level INTEGER CHECK (pending_level IS NULL OR pending_level > level),
  pending_started_at INTEGER CHECK (
    (pending_level IS NULL AND pending_started_at IS NULL)
    OR (pending_level IS NOT NULL AND pending_started_at IS NOT NULL)
  ),
  PRIMARY KEY (user_id, skill_id)
);
";

/// Opens the shared database file and ensures the skills table exists.
///
/// Called once at boot from `state()`, after `auth` has created the `users`
/// table.
pub fn open(app_data_dir: &Path) -> AppResult<Connection> {
    fs::create_dir_all(app_data_dir).map_err(|error| {
        tracing::error!(%error, "application data directory could not be created");
        AppError::StorageUnavailable
    })?;

    let path = app_data_dir.join(DATABASE_FILE_NAME);

    let connection = Connection::open(&path).map_err(|error| {
        tracing::error!(%error, "skills database could not be opened");
        AppError::StorageUnavailable
    })?;

    connection.busy_timeout(Duration::from_secs(5)).map_err(|error| {
        tracing::error!(%error, "skills database busy timeout could not be set");
        AppError::StorageUnavailable
    })?;

    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| {
            tracing::error!(%error, "skills foreign keys could not be enabled");
            AppError::StorageUnavailable
        })?;

    connection
        .execute_batch(CREATE_SKILL_PROGRESS_TABLE)
        .map_err(|error| {
            tracing::error!(%error, "skill progress table could not be created");
            AppError::StorageUnavailable
        })?;

    Ok(connection)
}
