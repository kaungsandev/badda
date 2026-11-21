/**
 * Event contracts shared by the UI (D14).
 *
 * Every payload type mirrors a struct in `src-tauri/src/core/events.rs`
 * field-for-field. Feature `api/` modules subscribe; components never do.
 */

/** `wallet:balance_changed` — one wallet was credited (ADR 0015). */
export const WALLET_BALANCE_CHANGED_EVENT = 'wallet:balance_changed'

/** Payload of `wallet:balance_changed`. Mirrors `WalletBalanceChanged`. */
export type WalletBalanceChangedDto = {
  userId: string
  balance: number
}
