# Feature — `wallet` (Rust)

## Responsibility

Owns the player's money (ADR 0015, ADR 0016): one integer balance per account,
stored in SQLite and read by any feature through `core::traits::WalletPort`. A
balance grows when the core credits a closed cafe shift and shrinks when the
market debits a purchase (`spend`). The UI cannot mint or drain money.

## Storage

The wallet opens its own connection to the database file the `auth` feature
created and creates one table with `CREATE TABLE IF NOT EXISTS`. It never writes
`PRAGMA user_version` and never touches the auth migration registry.

| Item | Value |
| --- | --- |
| File | `<app-data>/badda.sqlite3` |
| Table | `wallet_balances` |
| Columns | `user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE`, `balance INTEGER NOT NULL DEFAULT 0 CHECK (balance >= 0)` |
| Missing row | Reads as `0`; reading never creates it |
| First row | Created by the first successful credit |

Deleting an account deletes its wallet row through the foreign key. The `auth`
connection has foreign keys enabled, so the cascade runs there.

## Public surface

| Export | Kind | Consumer |
| --- | --- | --- |
| `commands::get_balance::get_balance` | Tauri command | `app::ipc` |
| `dto::{GetBalanceRequestDto, BalanceDto}` | wire types | `commands`, TS mirror |
| `WalletHandle` | mounted state type | `app::state`, commands |
| `state(app)` | constructor | `app::state::mount` |
| `register(builder)` | builder hook | `features::register` |

`WalletState` implements `core::traits::WalletPort` with `balance(user_id)`,
`credit(user_id, amount)` and `spend(user_id, amount)`. Commands receive
`State<'_, WalletHandle>` and never import `features::wallet` internals; the cafe
and the market reach the wallet only through the port.

## Commands

| Id | Request | Response |
| --- | --- | --- |
| `wallet.get_balance` | `{ request: { userId } }` | `{ ok: true, data: { userId, balance } }` |

An account without a row answers `0`. There is no public credit or spend
command: money is written only by the core.

## Events

| Kind | Id | Payload |
| --- | --- | --- |
| event | `wallet:balance_changed` | `{ userId, balance }` |

Emitted after a successful credit or spend, carrying the new balance. The id and
payload are declared in `core/events.rs` and mirrored in `src/lib/events/index.ts`.
A failed emit is logged; it never rolls the write back.

## Rules

| Rule | Where |
| --- | --- |
| One wallet per account, keyed by `user_id` | `infrastructure/database.rs` |
| Starting balance is `0`; a missing row is not an error | `domain/wallet.rs`, `infrastructure/sqlite_wallet_repository.rs` |
| A balance is never negative: `u64` in the domain, `CHECK (balance >= 0)` in SQLite | `domain/wallet.rs`, `infrastructure/database.rs` |
| Credit is an atomic upsert of `balance + amount` | `infrastructure/sqlite_wallet_repository.rs` |
| Spend is one conditional `UPDATE ... WHERE balance >= ?`; no prior read decides affordability | `infrastructure/sqlite_wallet_repository.rs` |
| A short balance answers `wallet.insufficient_funds` | `infrastructure/sqlite_wallet_repository.rs` |
| The wallet is the only writer of `wallet_balances` | `infrastructure/` |
| The event is emitted only after the write is committed | `mod.rs` |
| The wallet never writes the schema version | `infrastructure/database.rs` |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `get_balance.rs` — deserialise, one port call, return the DTO |
| `dto/` | `balance_dto.rs` — request and response wire types |
| `service/` | `wallet_service.rs` — read, credit and spend use cases |
| `domain/` | `wallet.rs` (value object), `ports.rs` (`WalletRepository`); no `rusqlite`, no `tauri`, no `std::fs` |
| `infrastructure/` | `database.rs` (connection + table), `sqlite_wallet_repository.rs` (queries) |
| `mod.rs` | façade: `WalletPort` implementation, `WalletHandle`, `state()`, `register()` |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| One SQLite connection behind a mutex | `infrastructure/sqlite_wallet_repository.rs` | process |
| Service and repository | `service/wallet_service.rs` | process |
| Application handle used to emit the event | `mod.rs` | process |

Mounted once in `app::state::mount`, after `auth` has opened the same database
file, so the `users` table exists when the wallet table is created.

## Not implemented

- No transfer, top-up or refund command: spending exists only as the market's
  internal `spend` call.
- No balance history and no shift record.
- No tests, fixtures or benchmarks.
