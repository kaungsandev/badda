use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{DiceBetRequestDto, DiceResultDto};
use crate::features::za::ZaHandle;

/// `za.play_dice` — place up to three dice bets for one roll (ADR 0024).
///
/// The service debits the total stake, rolls the dice and credits any winning
/// return; the command only unwraps the request.
#[tauri::command(rename = "za.play_dice")]
pub async fn play_dice(
    za: State<'_, ZaHandle>,
    request: DiceBetRequestDto,
) -> CommandOutcome<DiceResultDto> {
    Ok(CommandResponse::from_result(za.play_dice(
        &request.user_id,
        request.above,
        request.below,
        request.equal,
    )))
}
