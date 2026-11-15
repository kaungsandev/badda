use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::{params, Connection, ErrorCode, OptionalExtension};

use crate::core::error::AppError;
use crate::core::ids::UserId;
use crate::core::result::AppResult;

use crate::features::auth::domain::{PasswordHash, User, UserRepository, Username};

/// SQLite implementation of `UserRepository` (D9).
///
/// One connection, opened at boot, shared behind a mutex: SQLite is the only
/// writer and every command runs on the Tauri thread pool. No SQL exists
/// outside this file and `database.rs`.
pub struct SqliteUserRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteUserRepository {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    fn connection(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|error| {
            tracing::error!(%error, "database lock is poisoned");
            AppError::StorageUnavailable
        })
    }
}

impl UserRepository for SqliteUserRepository {
    fn insert(&self, user: &User) -> AppResult<()> {
        let connection = self.connection()?;

        connection
            .execute(
                "INSERT INTO users (id, username, password_hash) VALUES (?1, ?2, ?3)",
                params![
                    user.id().as_str(),
                    user.username().as_str(),
                    user.password_hash().as_str()
                ],
            )
            .map_err(|error| {
                if is_constraint_violation(&error) {
                    AppError::UsernameTaken
                } else {
                    tracing::error!(%error, "account could not be stored");
                    AppError::StorageUnavailable
                }
            })?;

        Ok(())
    }

    fn find_by_username(&self, username: &Username) -> AppResult<Option<User>> {
        let connection = self.connection()?;

        let row = connection
            .query_row(
                "SELECT id, username, password_hash FROM users WHERE username = ?1",
                params![username.as_str()],
                |row| {
                    let id: String = row.get(0)?;
                    let username: String = row.get(1)?;
                    let password_hash: String = row.get(2)?;
                    Ok((id, username, password_hash))
                },
            )
            .optional()
            .map_err(|error| {
                tracing::error!(%error, "account lookup failed");
                AppError::StorageUnavailable
            })?;

        match row {
            Some((id, username, password_hash)) => Ok(Some(User::new(
                UserId::parse(&id)?,
                Username::restore(username),
                PasswordHash::new(password_hash),
            ))),
            None => Ok(None),
        }
    }

    fn list(&self) -> AppResult<Vec<User>> {
        let connection = self.connection()?;

        let mut statement = connection
            .prepare("SELECT id, username, password_hash FROM users ORDER BY username ASC")
            .map_err(|error| {
                tracing::error!(%error, "account listing could not be prepared");
                AppError::StorageUnavailable
            })?;

        let rows = statement
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let username: String = row.get(1)?;
                let password_hash: String = row.get(2)?;
                Ok((id, username, password_hash))
            })
            .map_err(|error| {
                tracing::error!(%error, "accounts could not be read");
                AppError::StorageUnavailable
            })?;

        let mut users = Vec::new();

        for row in rows {
            let (id, username, password_hash) = row.map_err(|error| {
                tracing::error!(%error, "account row could not be read");
                AppError::StorageUnavailable
            })?;

            users.push(User::new(
                UserId::parse(&id)?,
                Username::restore(username),
                PasswordHash::new(password_hash),
            ));
        }

        Ok(users)
    }

    fn delete(&self, id: &UserId) -> AppResult<()> {
        let connection = self.connection()?;

        connection
            .execute("DELETE FROM users WHERE id = ?1", params![id.as_str()])
            .map_err(|error| {
                tracing::error!(%error, "account could not be removed");
                AppError::StorageUnavailable
            })?;

        Ok(())
    }
}

/// The insert can only violate the username uniqueness: the primary key is a
/// freshly generated UUID, so a constraint failure means "username taken".
fn is_constraint_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _) if failure.code == ErrorCode::ConstraintViolation
    )
}
