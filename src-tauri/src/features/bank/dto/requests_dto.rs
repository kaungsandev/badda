use serde::{Deserialize, Serialize};

/// Request of `bank.get_overview`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRequestDto {
    pub user_id: String,
}

/// Request of `bank.deposit_regular`, `bank.withdraw_regular`,
/// `bank.borrow_loan` and `bank.repay_loan`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmountRequestDto {
    pub user_id: String,
    pub amount: u64,
}

/// Request of `bank.open_fixed`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFixedRequestDto {
    pub user_id: String,
    pub plan_id: String,
    pub amount: u64,
}
