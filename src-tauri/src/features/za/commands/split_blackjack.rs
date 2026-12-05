use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackRequestDto, BlackjackStateDto};
use crate::features::za::ZaHandle;

/// `za.split_blackjack` — split the active same-rank pair into two hands
/// (ADR 0026).
#[tauri::command(rename = "za.split_blackjack")]
pub async fn split_blackjack(
    za: State<'_, ZaHandle>,
    request: BlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.split_blackjack(&request.user_id),
    ))
}
