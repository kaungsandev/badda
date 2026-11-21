use serde::{Deserialize, Serialize};

/// Request of `market.purchase`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseRequestDto {
    pub user_id: String,
    pub product_id: String,
}

/// Response of `market.purchase`: the new balance and the granted copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseDto {
    pub balance: u64,
    pub item_id: String,
}
