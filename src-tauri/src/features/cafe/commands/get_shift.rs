use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::ShiftDto;
use crate::features::cafe::CafeHandle;

/// `cafe.get_shift` — the current or last finished shift, advanced to now.
///
/// Answers `null` until the first `cafe.start_shift`.
#[tauri::command(rename = "cafe.get_shift")]
pub async fn get_shift(cafe: State<'_, CafeHandle>) -> CommandOutcome<Option<ShiftDto>> {
    let result: AppResult<Option<ShiftDto>> = cafe.get_shift();

    Ok(CommandResponse::from_result(result))
}
