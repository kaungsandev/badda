use serde::{Deserialize, Serialize};

/// Request of `wallet.get_balance`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBalanceRequestDto {
    pub user_id: String,
}

/// Response of `wallet.get_balance`: one account and its balance.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceDto {
    pub user_id: String,
    pub balance: u64,
}
