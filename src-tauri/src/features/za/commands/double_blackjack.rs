use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackRequestDto, BlackjackStateDto};
use crate::features::za::ZaHandle;

/// `za.double_blackjack` — double the active stake, take one card and stand
/// (ADR 0026).
#[tauri::command(rename = "za.double_blackjack")]
pub async fn double_blackjack(
    za: State<'_, ZaHandle>,
    request: BlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.double_blackjack(&request.user_id),
    ))
}
