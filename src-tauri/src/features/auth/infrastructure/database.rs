use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// File name of the database inside the application data directory.
const DATABASE_FILE_NAME: &str = "badda.sqlite3";

/// Numbered migrations, in order (D10). Append only: an entry is never edited
/// or reordered once it has run on a user's machine.
const MIGRATIONS: &[&str] = &[
    include_str!("../../../../migrations/0001_create_users.sql"),
    include_str!("../../../../migrations/0002_add_user_timezone.sql"),
];

/// Opens the database, applies pending migrations and returns the connection.
///
/// Called once at boot from the feature's `state()` constructor. The
/// connection is shared through a mutex by the SQLite repository.
pub fn open(app_data_dir: &Path) -> AppResult<Connection> {
    fs::create_dir_all(app_data_dir).map_err(|error| {
        tracing::error!(%error, "application data directory could not be created");
        AppError::StorageUnavailable
    })?;

    let path = app_data_dir.join(DATABASE_FILE_NAME);

    let connection = Connection::open(&path).map_err(|error| {
        tracing::error!(%error, "database could not be opened");
        AppError::StorageUnavailable
    })?;

    connection.busy_timeout(Duration::from_secs(5)).map_err(|error| {
        tracing::error!(%error, "database busy timeout could not be set");
        AppError::StorageUnavailable
    })?;

    connection
        .pragma_update(None, "foreign_keys", "ON")
        .map_err(|error| {
            tracing::error!(%error, "foreign keys could not be enabled");
            AppError::StorageUnavailable
        })?;

    apply_migrations(&connection)?;

    Ok(connection)
}

/// `PRAGMA user_version` is the schema version. Each pending migration runs
/// in its own transaction with the version bump, so a failure leaves the
/// database at the last complete version.
fn apply_migrations(connection: &Connection) -> AppResult<()> {
    let current_version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|error| {
            tracing::error!(%error, "schema version could not be read");
            AppError::StorageUnavailable
        })?;

    for (index, sql) in MIGRATIONS.iter().enumerate() {
        let version = (index as i64) + 1;

        if version <= current_version {
            continue;
        }

        let transaction = connection.unchecked_transaction().map_err(|error| {
            tracing::error!(%error, "migration transaction could not be started");
            AppError::StorageUnavailable
        })?;

        transaction.execute_batch(sql).map_err(|error| {
            tracing::error!(version, %error, "migration could not be applied");
            AppError::StorageUnavailable
        })?;

        transaction
            .pragma_update(None, "user_version", version)
            .map_err(|error| {
                tracing::error!(version, %error, "schema version could not be written");
                AppError::StorageUnavailable
            })?;

        transaction.commit().map_err(|error| {
            tracing::error!(version, %error, "migration could not be committed");
            AppError::StorageUnavailable
        })?;

        tracing::info!(version, "migration applied");
    }

    Ok(())
}
