use crate::core::result::AppResult;

use super::OwnedItem;

/// Persistence boundary of the inventory (repository pattern, ADR 0018).
///
/// Implemented by `infrastructure/sqlite_inventory_repository.rs`; the service
/// depends on this trait, never on SQLite.
pub trait InventoryRepository: Send + Sync {
    /// Stores one owned row.
    fn insert(&self, item: &OwnedItem) -> AppResult<()>;

    /// Every row of one account, newest first.
    fn list_by_user(&self, user_id: &str) -> AppResult<Vec<OwnedItem>>;
}
