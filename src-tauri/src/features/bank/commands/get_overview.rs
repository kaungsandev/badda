use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{BankOverviewDto, UserRequestDto};
use crate::features::bank::BankHandle;

/// `bank.get_overview` — the fresh bank state of one account (ADR 0025).
///
/// The service applies every missed local midnight before answering; the
/// command only unwraps the request.
#[tauri::command(rename = "bank.get_overview")]
pub async fn get_overview(
    bank: State<'_, BankHandle>,
    request: UserRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(
        bank.overview(&request.user_id),
    ))
}
