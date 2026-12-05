use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::za::dto::{BlackjackStateDto, DealBlackjackRequestDto};
use crate::features::za::ZaHandle;

/// `za.deal_blackjack` — stake a bet and deal a fresh round (ADR 0026).
///
/// The service debits the bet, builds and shuffles a new deck and settles a
/// natural immediately; the command only unwraps the request.
#[tauri::command(rename = "za.deal_blackjack")]
pub async fn deal_blackjack(
    za: State<'_, ZaHandle>,
    request: DealBlackjackRequestDto,
) -> CommandOutcome<BlackjackStateDto> {
    Ok(CommandResponse::from_result(
        za.deal_blackjack(&request.user_id, request.bet),
    ))
}
