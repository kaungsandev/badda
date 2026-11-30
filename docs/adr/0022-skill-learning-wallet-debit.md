# ADR 0022 — Wallet spend callers: market purchases and skill learning

- **Status:** accepted
- **Date:** 2026-11-22
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** ADR-0016

## Context

ADR 0016 added `WalletPort::spend` so a market purchase could debit a wallet
atomically. Rule 5 of that record restricted the caller to the market purchase
service, and rule 1 named only `market_service.rs` as a call site.

Skill learning also costs money. Each level is paid for from the same wallet,
and a level that was paid for but not stored must be refunded. Without a
decision, the skills feature would either need a second money store or would
have to write `wallet_balances` directly, which the wallet owns.

## Decision

1. `core::traits::WalletPort` keeps its `spend` and `credit` signatures.
2. `spend` is called by two services: the market purchase service and the
   skills learning service. No command exposes it.
3. `credit` is called by three services: the cafe payout service, the market
   refund path and the skills refund path. No command exposes it.
4. Skill learning pays `level_cost(skill.base_cost(), target)` once, before it
   writes the pending level.
5. The order is fixed: `spend`, then `save_progress`. A failed debit stops the
   learning call and leaves no progress row.
6. A failed `save_progress` triggers exactly one `credit` of the same amount.
   The credit failure is logged; it is not queued by the skills feature.
7. Every other rule of ADR 0016 remains in force: the conditional `UPDATE`,
   `wallet.insufficient_funds`, the zero-amount behaviour, the
   `wallet:balance_changed` event, the wallet as sole table writer, and the
   market refund queue.
8. The market and the skills feature never open `wallet_balances`; both reach
   it only through `WalletPort`.

## Consequences

**Positive**

- Skill learning uses the same atomic debit and affordability check as a
  market purchase.
- A failed progress write does not silently cost the player the level price.
- The existing wallet event keeps any balance display correct after learning.

**Negative**

- `spend` and `credit` now have more than one caller, so the caller lists in
  ADR 0016 could no longer be read as exhaustive.
- A failed skills refund is logged rather than retried, unlike a failed market
  refund.
- Two features share one payment port, so a change to its semantics affects
  both purchase and learning flows.

## Rules enforced

1. `WalletPort::spend` appears only in
   `src-tauri/src/features/market/service/market_service.rs` and
   `src-tauri/src/features/skills/service/skill_service.rs`.
2. `WalletPort::credit` appears only in the cafe service, the market service and
   the skills service.
3. No command in any feature calls `spend` or `credit`.
4. The skills service debits before calling `save_progress`.
5. A failed `save_progress` calls `credit` once with the same amount, then
   returns the storage error.
6. `wallet_balances` is written only by
   `src-tauri/src/features/wallet/infrastructure/sqlite_wallet_repository.rs`.
7. The market refund queue from ADR 0016 remains unchanged.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| A second balance table owned by skills | Money would have two owners and two sources of truth |
| Skills writes `wallet_balances` directly | The wallet owns that table; cross-feature table writes are forbidden |
| Adding `wallet.spend` as a command | The UI could choose an arbitrary debit amount |
| Making the market perform skill payments | The market would import another feature's intent |
| Skipping the refund on a failed progress write | The player would lose money for a level they never received |
