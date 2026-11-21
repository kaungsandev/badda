use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::ShiftDto;
use crate::features::cafe::CafeHandle;

/// `cafe.abandon_shift` — end the shift before its length.
///
/// The queue and the active cup are discarded and the payout is halved. The
/// finished snapshot stays readable until the next `cafe.start_shift`.
#[tauri::command(rename = "cafe.abandon_shift")]
pub async fn abandon_shift(cafe: State<'_, CafeHandle>) -> CommandOutcome<ShiftDto> {
    let result: AppResult<ShiftDto> = cafe.abandon_shift();

    Ok(CommandResponse::from_result(result))
}
