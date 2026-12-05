use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackRequestDto, BlackjackStateDto};
use crate::features::za::ZaHandle;

/// `za.stand_blackjack` — end the active hand and let the next one or the
/// dealer act (ADR 0026).
#[tauri::command(rename = "za.stand_blackjack")]
pub async fn stand_blackjack(
    za: State<'_, ZaHandle>,
    request: BlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.stand_blackjack(&request.user_id),
    ))
}
