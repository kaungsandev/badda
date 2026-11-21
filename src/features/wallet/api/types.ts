/**
 * Wire types of the `wallet` feature.
 *
 * Every type here mirrors a Rust DTO under
 * `src-tauri/src/features/wallet/dto/` field-for-field (ADR 0003). The Rust
 * side is the source of truth: this file never gains a field it does not have.
 */

/** Request of `wallet.get_balance`. Mirrors `GetBalanceRequestDto`. */
export type GetBalanceRequestDto = {
  userId: string
}

/** Response of `wallet.get_balance`. Mirrors `BalanceDto`. */
export type BalanceDto = {
  userId: string
  balance: number
}
