use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{AmountRequestDto, BankOverviewDto};
use crate::features::bank::BankHandle;

/// `bank.deposit_regular` — move wallet money into the regular saving.
#[tauri::command(rename = "bank.deposit_regular")]
pub async fn deposit_regular(
    bank: State<'_, BankHandle>,
    request: AmountRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(
        bank.deposit_regular(&request.user_id, request.amount),
    ))
}
