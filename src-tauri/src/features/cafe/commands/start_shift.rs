use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::{ShiftDto, StartShiftRequestDto};
use crate::features::cafe::CafeHandle;

/// `cafe.start_shift` — open a new shift owned by the signed-in account and
/// admit the first customer.
///
/// Fails with `cafe.shift_already_running` while a shift is unfinished; a
/// finished shift is replaced. The payout is credited to `userId` when the
/// shift closes (ADR 0015).
#[tauri::command(rename = "cafe.start_shift")]
pub async fn start_shift(
    cafe: State<'_, CafeHandle>,
    request: StartShiftRequestDto,
) -> CommandOutcome<ShiftDto> {
    let result: AppResult<ShiftDto> = cafe.start_shift(&request.user_id);

    Ok(CommandResponse::from_result(result))
}
