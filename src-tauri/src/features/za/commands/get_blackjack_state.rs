use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackRequestDto, BlackjackStateDto};
use crate::features::za::ZaHandle;

/// `za.get_blackjack_state` — the current or last finished round (ADR 0026).
///
/// Also retries a settlement credit that failed earlier. An account without a
/// round answers the idle state with its wallet balance.
#[tauri::command(rename = "za.get_blackjack_state")]
pub async fn get_blackjack_state(
    za: State<'_, ZaHandle>,
    request: BlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.get_blackjack_state(&request.user_id),
    ))
}
