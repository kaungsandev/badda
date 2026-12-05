use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackRequestDto, BlackjackStateDto};
use crate::features::za::ZaHandle;

/// `za.hit_blackjack` — take one more card for the active hand (ADR 0026).
#[tauri::command(rename = "za.hit_blackjack")]
pub async fn hit_blackjack(
    za: State<'_, ZaHandle>,
    request: BlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.hit_blackjack(&request.user_id),
    ))
}
