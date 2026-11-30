use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};

use crate::core::error::AppError;
use crate::core::result::AppResult;

use crate::features::skills::domain::{SkillId, SkillProgress, SkillRepository};

/// SQLite implementation of `SkillRepository`.
///
/// One connection, opened at boot, shared behind a mutex. No SQL exists
/// outside this file and `database.rs`.
pub struct SqliteSkillRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteSkillRepository {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    fn connection(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|error| {
            tracing::error!(%error, "skills database lock is poisoned");
            AppError::StorageUnavailable
        })
    }
}

impl SkillRepository for SqliteSkillRepository {
    fn progress(&self, user_id: &str, skill_id: &str) -> AppResult<SkillProgress> {
        let connection = self.connection()?;

        let stored = connection
            .query_row(
                "SELECT level, pending_level, pending_started_at
                 FROM skill_progress WHERE user_id = ?1 AND skill_id = ?2",
                params![user_id, skill_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, Option<i64>>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| {
                tracing::error!(%error, "skill progress could not be read");
                AppError::StorageUnavailable
            })?;

        match stored {
            Some((level, pending_level, pending_started_at)) => {
                to_progress(skill_id, level, pending_level, pending_started_at)
            }
            None => Ok(SkillProgress::empty(SkillId::new(skill_id))),
        }
    }

    fn list_progress(&self, user_id: &str) -> AppResult<Vec<SkillProgress>> {
        let connection = self.connection()?;

        let mut statement = connection
            .prepare(
                "SELECT skill_id, level, pending_level, pending_started_at
                 FROM skill_progress WHERE user_id = ?1 ORDER BY skill_id",
            )
            .map_err(|error| {
                tracing::error!(%error, "skill progress list could not be prepared");
                AppError::StorageUnavailable
            })?;

        let rows = statement
            .query_map([user_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                ))
            })
            .map_err(|error| {
                tracing::error!(%error, "skill progress list could not be read");
                AppError::StorageUnavailable
            })?;

        let mut progress = Vec::new();

        for row in rows {
            let (skill_id, level, pending_level, pending_started_at) =
                row.map_err(|error| {
                    tracing::error!(%error, "skill progress row could not be read");
                    AppError::StorageUnavailable
                })?;

            progress.push(to_progress(
                &skill_id,
                level,
                pending_level,
                pending_started_at,
            )?);
        }

        Ok(progress)
    }

    fn save_progress(&self, user_id: &str, progress: &SkillProgress) -> AppResult<()> {
        let connection = self.connection()?;

        let level = i64::try_from(progress.level()).map_err(|error| {
            tracing::error!(%error, "skill level does not fit the database integer");
            AppError::StorageUnavailable
        })?;

        let pending_level = optional_i64(progress.pending_level())?;
        let pending_started_at = optional_i64(progress.pending_started_at())?;

        connection
            .execute(
                "INSERT INTO skill_progress
                   (user_id, skill_id, level, pending_level, pending_started_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(user_id, skill_id) DO UPDATE SET
                   level = excluded.level,
                   pending_level = excluded.pending_level,
                   pending_started_at = excluded.pending_started_at",
                params![
                    user_id,
                    progress.skill_id().as_str(),
                    level,
                    pending_level,
                    pending_started_at
                ],
            )
            .map_err(|error| {
                tracing::error!(%error, "skill progress could not be written");
                AppError::StorageUnavailable
            })?;

        Ok(())
    }
}

fn optional_i64(value: Option<u64>) -> AppResult<Option<i64>> {
    match value {
        None => Ok(None),
        Some(value) => i64::try_from(value)
            .map(Some)
            .map_err(|error| {
                tracing::error!(%error, "skill timestamp does not fit the database integer");
                AppError::StorageUnavailable
            }),
    }
}

fn optional_u32(value: Option<i64>) -> AppResult<Option<u32>> {
    match value {
        None => Ok(None),
        Some(value) => u32::try_from(value)
            .map(Some)
            .map_err(|error| {
                tracing::error!(%error, "stored skill level is not a valid level");
                AppError::StorageUnavailable
            }),
    }
}

fn optional_stored_timestamp(value: Option<i64>) -> AppResult<Option<u64>> {
    match value {
        None => Ok(None),
        Some(value) => u64::try_from(value)
            .map(Some)
            .map_err(|error| {
                tracing::error!(%error, "stored skill timestamp is not valid");
                AppError::StorageUnavailable
            }),
    }
}

fn to_progress(
    skill_id: &str,
    level: i64,
    pending_level: Option<i64>,
    pending_started_at: Option<i64>,
) -> AppResult<SkillProgress> {
    let level = u32::try_from(level).map_err(|error| {
        tracing::error!(%error, "stored skill level is not a valid level");
        AppError::StorageUnavailable
    })?;

    Ok(SkillProgress::new(
        SkillId::new(skill_id),
        level,
        optional_u32(pending_level)?,
        optional_stored_timestamp(pending_started_at)?,
    ))
}
