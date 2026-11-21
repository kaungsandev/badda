use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::inventory::dto::{ListItemsRequestDto, OwnedItemDto, OwnedItemsDto};
use crate::features::inventory::InventoryHandle;

/// `inventory.list_items` — every copy the account owns, newest first.
///
/// The rows carry the product id and the remaining cups only (ADR 0018); the UI
/// joins them with `market.list_products` for names, prices and effects.
#[tauri::command(rename = "inventory.list_items")]
pub async fn list_items(
    inventory: State<'_, InventoryHandle>,
    request: ListItemsRequestDto,
) -> CommandOutcome<OwnedItemsDto> {
    let result: AppResult<OwnedItemsDto> = inventory
        .list_items(&request.user_id)
        .map(|items| OwnedItemsDto {
            items: items.iter().map(OwnedItemDto::from).collect(),
        });

    Ok(CommandResponse::from_result(result))
}
