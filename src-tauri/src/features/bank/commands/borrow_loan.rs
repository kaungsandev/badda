use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};

use crate::features::bank::dto::{AmountRequestDto, BankOverviewDto};
use crate::features::bank::BankHandle;

/// `bank.borrow_loan` — borrow against the regular saving.
#[tauri::command(rename = "bank.borrow_loan")]
pub async fn borrow_loan(
    bank: State<'_, BankHandle>,
    request: AmountRequestDto,
) -> CommandOutcome<BankOverviewDto> {
    Ok(CommandResponse::from_result(
        bank.borrow_loan(&request.user_id, request.amount),
    ))
}
