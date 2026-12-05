use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{AmountRequestDto, BankOverviewDto};
use crate::features::bank::BankHandle;

/// `bank.repay_loan` — repay loan interest and principal from the regular
/// saving.
#[tauri::command(rename = "bank.repay_loan")]
pub async fn repay_loan(
    bank: State<'_, BankHandle>,
    request: AmountRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(
        bank.repay_loan(&request.user_id, request.amount),
    ))
}
