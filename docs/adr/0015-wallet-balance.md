# ADR 0015 — Wallet: one balance per player, credited by the core at shift close

- **Status:** accepted (amended by ADR-0016)
- **Date:** 2026-11-16
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The cafe shift pays a share of the served revenue when it closes (ADR 0014), but
the payout has nowhere to go. The player needs one money balance that survives a
restart, appears in the sidebar, and can be read by features that do not exist
yet.

Two forces constrain the design. The Rust core has no signed-in session: `auth`
verifies an account and hands it back to the UI, then forgets it. And money must
have exactly one writer — a UI that can credit itself can mint money.

## Decision

1. Add a `wallet` feature pair: `src/features/wallet/` and
   `src-tauri/src/features/wallet/`.
2. One wallet per account, one integer balance in whole game units. The table is
   `wallet_balances(user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE, balance INTEGER NOT NULL DEFAULT 0 CHECK (balance >= 0))`
   in the existing `<app-data>/badda.sqlite3`.
3. The wallet owns its table. `infrastructure/database.rs` of the `wallet`
   feature creates it with `CREATE TABLE IF NOT EXISTS`; the `auth` migration
   registry and `PRAGMA user_version` are not touched.
4. The starting balance is `0`. An account without a row reads as `0` and no row
   is created by reading; the first credit creates it.
5. `core::traits::WalletPort` is the only cross-feature surface:
   `balance(user_id)` and `credit(user_id, amount)`. The wallet implements it,
   the cafe consumes it, `app::state` injects it.
6. The cafe credits exactly once per shift close — natural close and
   `cafe.abandon_shift` alike — through `WalletPort`, using the account id the UI
   supplied to `cafe.start_shift`. No shift record and no balance history are
   stored.
7. An uncredited payout stays queued in the cafe service and is retried on later
   cafe calls. A failed write never drops money.
8. The UI supplies the player id: `cafe.start_shift` takes `{ userId }` and
   `wallet.get_balance` takes `{ userId }`. No session state is added to the
   core and no auth command changes.
9. `wallet.get_balance` is the only public wallet command. There is no public
   credit command, so the UI cannot mint money.
10. After a successful credit the wallet emits `wallet:balance_changed` with
    `{ userId, balance }`. Emission is best-effort: a failed emit is logged and
    the credit stands. The sidebar subscribes and refreshes.
11. The wallet opens its own connection to `badda.sqlite3` with foreign keys on,
    a busy timeout and no schema-version write. It is the only writer of
    `wallet_balances`.

## Consequences

**Positive**

- Money has one owner, one storage location and one write path.
- The balance survives a restart and is readable by any future feature through a
  core port instead of a cross-feature import.
- The cafe cannot lose a payout to a transient write failure.
- The UI still cannot invent money or choose an amount.

**Negative**

- Every future money command must carry `userId`, because the core holds no
  session.
- Two connections open the same database file; the busy timeout and the single
  writer of each table keep them apart.
- The wallet schema is created outside the numbered migration registry, so it
  must stay idempotent.

## Rules enforced

1. `features/wallet/domain/` imports no `rusqlite`, no `tauri` and no `std::fs`.
2. `wallet_balances` is created only in
   `src-tauri/src/features/wallet/infrastructure/database.rs`; that file never
   writes `PRAGMA user_version`.
3. A balance read for an account without a row answers `0` and creates no row.
4. `WalletPort::credit` is called only by
   `src-tauri/src/features/cafe/service/cafe_service.rs`; no command exposes it.
5. A shift records its payout at most once; the recorded amount stays queued
   until `credit` succeeds and is never queued twice.
6. `wallet.get_balance` answers `{ userId, balance }`; `wallet:balance_changed`
   carries the same fields.
7. The TypeScript mirror lives in `src/features/wallet/api/types.ts`; the event
   contract is mirrored in `src/lib/events/index.ts` field-for-field.
8. No shift table, no shift history and no balance history exist.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| The UI credits the wallet after reading the result | The UI could mint money, and closing the screen would lose the payout |
| Storing the balance in the `users` table | Joins the wallet to the auth schema and its migration registry |
| A numbered migration via the auth registry | The approved design gives the wallet its own table and leaves the auth registry untouched |
| A signed-in session in the Rust core | Changes auth command signatures and adds state for an identity the UI already holds |
| One shared SQLite connection across features | Couples features at the infrastructure level; the repository trait is the boundary |
| Storing each shift or each credit | Only the balance is assigned; history is not |
| Emitting the event from a shift ticker | There is no ticker (ADR 0014); the credit itself is the moment worth pushing |
