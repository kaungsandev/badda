use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::market::dto::ProductListDto;
use crate::features::market::MarketHandle;

/// `market.list_products` — the static catalogue (ADR 0018 rule 10).
///
/// The service also retries any queued refund from an earlier purchase
/// (ADR 0016 rule 8).
#[tauri::command(rename = "market.list_products")]
pub async fn list_products(market: State<'_, MarketHandle>) -> CommandOutcome<ProductListDto> {
    let products = market.list_products();

    Ok(CommandResponse::from_result(Ok(products)))
}
