use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{AmountRequestDto, BankOverviewDto};
use crate::features::bank::BankHandle;

/// `bank.withdraw_regular` — move regular saving money back to the wallet.
#[tauri::command(rename = "bank.withdraw_regular")]
pub async fn withdraw_regular(
    bank: State<'_, BankHandle>,
    request: AmountRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(
        bank.withdraw_regular(&request.user_id, request.amount),
    ))
}
