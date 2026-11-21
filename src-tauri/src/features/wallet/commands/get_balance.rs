use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::wallet::dto::{BalanceDto, GetBalanceRequestDto};
use crate::features::wallet::WalletHandle;

/// `wallet.get_balance` — the account's balance, in whole game units.
///
/// An account without a wallet row answers `0`; reading never creates one.
/// There is no credit command: money is written only by the core (ADR 0015).
#[tauri::command(rename = "wallet.get_balance")]
pub async fn get_balance(
    wallet: State<'_, WalletHandle>,
    request: GetBalanceRequestDto,
) -> CommandOutcome<BalanceDto> {
    let user_id = request.user_id;
    let balance = wallet.balance(&user_id);
    let result: AppResult<BalanceDto> = balance.map(|balance| BalanceDto { user_id, balance });

    Ok(CommandResponse::from_result(result))
}
