use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::market::dto::{PurchaseDto, PurchaseRequestDto};
use crate::features::market::MarketHandle;

/// `market.purchase` — buy one product for the account.
///
/// The service debits the wallet and grants the copy (ADR 0016, ADR 0018); the
/// command only unwraps the request and maps the result.
#[tauri::command(rename = "market.purchase")]
pub async fn purchase(
    market: State<'_, MarketHandle>,
    request: PurchaseRequestDto,
) -> CommandOutcome<PurchaseDto> {
    let result: AppResult<PurchaseDto> = market.purchase(&request.user_id, &request.product_id);

    Ok(CommandResponse::from_result(result))
}
