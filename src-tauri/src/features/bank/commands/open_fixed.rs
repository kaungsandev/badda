use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{BankOverviewDto, OpenFixedRequestDto};
use crate::features::bank::BankHandle;

/// `bank.open_fixed` — open one fixed deposit from wallet money.
#[tauri::command(rename = "bank.open_fixed")]
pub async fn open_fixed(
    bank: State<'_, BankHandle>,
    request: OpenFixedRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(bank.open_fixed(
        &request.user_id,
        &request.plan_id,
        request.amount,
    )))
}
