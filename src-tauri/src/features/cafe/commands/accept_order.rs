use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::{AcceptOrderRequestDto, ShiftDto};
use crate::features::cafe::CafeHandle;

/// `cafe.accept_order` — take one waiting ticket into the build area.
///
/// Only one cup is built at a time: `cafe.order_in_progress` when another cup
/// is active, `cafe.order_not_queued` when the id is not waiting.
#[tauri::command(rename = "cafe.accept_order")]
pub async fn accept_order(
    cafe: State<'_, CafeHandle>,
    request: AcceptOrderRequestDto,
) -> CommandOutcome<ShiftDto> {
    let result: AppResult<ShiftDto> = cafe.accept_order(request.order_id);

    Ok(CommandResponse::from_result(result))
}
