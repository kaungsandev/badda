use std::sync::Arc;

use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;

use crate::features::inventory::domain::{InventoryRepository, OwnedItem};

/// Use cases of the inventory: grant a purchased copy and list an account's
/// copies (ADR 0018).
pub struct InventoryService {
    repository: Arc<dyn InventoryRepository>,
}

impl InventoryService {
    pub fn new(repository: Arc<dyn InventoryRepository>) -> Self {
        Self { repository }
    }

    /// Stores one owned copy with its full lifespan and answers its identity.
    pub fn grant(
        &self,
        user_id: &str,
        product_id: &str,
        lifespan_cups: u64,
    ) -> AppResult<OwnedItemId> {
        let item = OwnedItem::grant(user_id, product_id, lifespan_cups)?;
        let id = item.id().clone();

        self.repository.insert(&item)?;

        Ok(id)
    }

    /// Every copy the account owns, newest first.
    pub fn list_items(&self, user_id: &str) -> AppResult<Vec<OwnedItem>> {
        self.repository.list_by_user(user_id)
    }
}
