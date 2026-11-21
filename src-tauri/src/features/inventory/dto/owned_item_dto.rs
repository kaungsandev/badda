use serde::{Deserialize, Serialize};

use crate::features::inventory::domain::OwnedItem;

/// One owned copy as it crosses the IPC boundary (ADR 0018).
///
/// The row carries the product id and the remaining cups only; name, total
/// lifespan and effects are read from the market catalogue.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedItemDto {
    pub id: String,
    pub user_id: String,
    pub product_id: String,
    pub remaining_cups: u64,
}

impl From<&OwnedItem> for OwnedItemDto {
    fn from(item: &OwnedItem) -> Self {
        Self {
            id: item.id().as_str().to_owned(),
            user_id: item.user_id().to_owned(),
            product_id: item.product_id().to_owned(),
            remaining_cups: item.remaining_cups(),
        }
    }
}

/// Request of `inventory.list_items`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListItemsRequestDto {
    pub user_id: String,
}

/// Response of `inventory.list_items`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedItemsDto {
    pub items: Vec<OwnedItemDto>,
}
