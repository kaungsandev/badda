use serde::{Deserialize, Serialize};

/// Request of `za.play_dice` (ADR 0024).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiceBetRequestDto {
    pub user_id: String,
    pub above: u64,
    pub below: u64,
    pub equal: u64,
}

/// Response of `za.play_dice`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiceResultDto {
    pub die_one: u8,
    pub die_two: u8,
    pub total: u8,
    pub outcome: String,
    pub stake: u64,
    pub payout: u64,
    pub balance: u64,
}
