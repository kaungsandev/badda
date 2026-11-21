use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};

use crate::core::error::AppError;
use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;

use crate::features::inventory::domain::{InventoryRepository, OwnedItem};

/// SQLite implementation of `InventoryRepository` (ADR 0018).
///
/// One connection, opened at boot, shared behind a mutex: the inventory is the
/// only writer of `owned_items`. No SQL exists outside this file and
/// `database.rs`.
pub struct SqliteInventoryRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteInventoryRepository {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    fn connection(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|error| {
            tracing::error!(%error, "inventory database lock is poisoned");
            AppError::StorageUnavailable
        })
    }
}

impl InventoryRepository for SqliteInventoryRepository {
    fn insert(&self, item: &OwnedItem) -> AppResult<()> {
        let connection = self.connection()?;

        let remaining_cups = i64::try_from(item.remaining_cups()).map_err(|error| {
            tracing::error!(%error, "item lifespan does not fit the database integer");
            AppError::StorageUnavailable
        })?;

        let acquired_at = now_timestamp()?;

        connection
            .execute(
                "INSERT INTO owned_items (id, user_id, product_id, remaining_cups, acquired_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    item.id().as_str(),
                    item.user_id(),
                    item.product_id(),
                    remaining_cups,
                    acquired_at,
                ],
            )
            .map_err(|error| {
                tracing::error!(%error, "owned item could not be written");
                AppError::StorageUnavailable
            })?;

        Ok(())
    }

    fn list_by_user(&self, user_id: &str) -> AppResult<Vec<OwnedItem>> {
        let connection = self.connection()?;

        let mut statement = connection
            .prepare(
                "SELECT id, user_id, product_id, remaining_cups
                 FROM owned_items WHERE user_id = ?1
                 ORDER BY acquired_at DESC, id ASC",
            )
            .map_err(|error| {
                tracing::error!(%error, "owned items could not be queried");
                AppError::StorageUnavailable
            })?;

        let rows = statement
            .query_map([user_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(|error| {
                tracing::error!(%error, "owned items could not be read");
                AppError::StorageUnavailable
            })?;

        let mut items = Vec::new();

        for row in rows {
            let (id, user_id, product_id, remaining_cups) = row.map_err(|error| {
                tracing::error!(%error, "owned item row could not be read");
                AppError::StorageUnavailable
            })?;

            let id = OwnedItemId::parse(&id)?;

            let remaining_cups = u64::try_from(remaining_cups).map_err(|error| {
                tracing::error!(%error, "stored item lifespan is not a non-negative integer");
                AppError::StorageUnavailable
            })?;

            items.push(OwnedItem::restore(
                id,
                user_id,
                product_id,
                remaining_cups,
            ));
        }

        Ok(items)
    }
}

/// Millisecond timestamp, so two grants in the same session keep their order.
fn now_timestamp() -> AppResult<String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| {
            tracing::error!(%error, "system time is before the Unix epoch");
            AppError::StorageUnavailable
        })?
        .as_millis();

    Ok(format!("{millis:013}"))
}
