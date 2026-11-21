//! Event ids and payload envelopes (D14).
//!
//! A contract is an **event** only when it is streamed, pushed or consumed by
//! more than one listener; otherwise it is a command. Ids follow
//! `<feature>:<event>` and payloads are typed here, then mirrored in
//! `src/lib/events`.

use serde::Serialize;

/// `wallet:balance_changed` — a wallet was credited (ADR 0015).
pub const WALLET_BALANCE_CHANGED_EVENT: &str = "wallet:balance_changed";

/// Payload of `wallet:balance_changed`: the new balance of one account.
///
/// Mirrored in `src/lib/events/index.ts` field-for-field.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletBalanceChanged {
    pub user_id: String,
    pub balance: u64,
}
