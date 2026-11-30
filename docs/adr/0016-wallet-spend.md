# ADR 0016 — Wallet: `spend` is the second write path, used only by a purchase

- **Status:** superseded by ADR-0022
- **Date:** 2026-11-20
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** — (amends ADR 0015 rules 4 and 6)

## Context

ADR 0015 gave the wallet one write path, `WalletPort::credit`, callable only by
the cafe service, and stated that money has one write path. The market sells
products, so a purchase must remove money.

A debit cannot be expressed through `credit`: the port takes `u64`, and
`wallet_balances` carries `CHECK (balance >= 0)`, so a negative credit is
neither expressible nor safe. A read-then-write (`balance`, then
`credit(balance - price)`) leaves the affordability check outside the database
and interleaves badly.

A purchase also crosses two tables: `wallet_balances` belongs to the wallet and
the owned-item rows belong to the inventory. No feature writes another
feature's table (§4.2), so the two writes cannot be one SQL transaction.

## Decision

1. `core::traits::WalletPort` gains `spend(user_id, amount) -> AppResult<u64>`,
   returning the new balance.
2. Amounts are whole Kyats. `amount == 0` answers the current balance, writes
   nothing and emits nothing.
3. A debit is one conditional statement:
   `UPDATE wallet_balances SET balance = balance - ?1 WHERE user_id = ?2 AND balance >= ?1`.
   It never reads the balance first.
4. Zero updated rows — missing row or insufficient balance — answer
   `AppError::WalletInsufficientFunds`, code `wallet.insufficient_funds`.
5. `spend` is called only by the market purchase service. No command exposes
   it.
6. `credit` keeps its cafe caller (ADR 0015 rule 6) and gains one more: the
   market refunds a debit whose granted item could not be stored. No other
   caller exists.
7. The purchase order is fixed: `spend`, then `grant`, and on a `grant` failure
   `credit` the same amount back.
8. A refund that itself fails stays queued in the market service and is retried
   on later market calls, mirroring the cafe payout queue (ADR 0015 rule 7). A
   failed refund is never dropped.
9. A successful `spend` emits `wallet:balance_changed` with `{ userId, balance }`,
   the same payload and the same best-effort rule as `credit`.
10. `wallet.get_balance` remains the only public wallet command.
11. The wallet remains the only writer of `wallet_balances`; the market never
    opens that table.

## Consequences

**Positive**

- A purchase debits atomically; affordability is decided by the database, not
  by a prior read.
- The UI still cannot choose an amount, mint money or empty a wallet.
- A failed product write never costs the player money.
- The existing `wallet:balance_changed` subscription keeps the sidebar correct
  after a purchase without a new event.

**Negative**

- A purchase is compensated, not transactional: a refund can be delayed.
- `credit` now has two callers, so "money moves only in the cafe" no longer
  holds.
- Every spend carries `userId`, like every credit, because the core holds no
  session.
- The market service owns a second retry queue, of the same shape as the
  cafe's.

## Rules enforced

1. `WalletPort::spend` is called only from
   `src-tauri/src/features/market/service/market_service.rs`.
2. `WalletPort::credit` is called only from
   `src-tauri/src/features/cafe/service/cafe_service.rs` and
   `src-tauri/src/features/market/service/market_service.rs`.
3. The debit is a single `UPDATE ... WHERE balance >= ?`; no `SELECT` precedes
   it in the repository method.
4. A failed debit produces only `wallet.insufficient_funds`.
5. No command calls `spend` or `credit`.
6. `wallet_balances` is written only by
   `src-tauri/src/features/wallet/infrastructure/sqlite_wallet_repository.rs`.
7. A failed grant is followed by exactly one refund attempt for the same
   amount; a failed refund stays queued and is retried before any later
   purchase.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| The market writes `wallet_balances` directly | The wallet owns its table; a second writer breaks the single-writer rule |
| `credit` with a negative amount | The port takes `u64` and the CHECK constraint forbids a negative balance; affordability would go unchecked |
| Read the balance, then credit the difference | Read-modify-write interleaves and moves the affordability check out of the database |
| Grant the item first, then debit | A failed debit leaves a free item |
| One shared transaction across wallet and inventory | Two features, two connections; one feature writing another's table is forbidden |
| No refund path, "the write rarely fails" | Money would be lost silently |
| A public `wallet.spend` command | The UI could drain a wallet |
