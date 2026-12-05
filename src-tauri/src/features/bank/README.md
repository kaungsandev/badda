# Feature — `bank` (Rust)

## Responsibility

The bank owns the player's savings and debt (ADR 0025): a regular saving that
earns interest at each local midnight, fixed deposits with terms snapshotted at
open, and at most one active loan. It owns three SQLite tables and moves money
between the wallet and the bank only through `WalletPort`. It reads the account
timezone through `AuthPort` and never imports the `auth` or `wallet` feature
modules.

## Commands

| Id | Request | Result | Notes |
| --- | --- | --- | --- |
| `bank.get_overview` | `{ userId }` | `BankOverviewDto` | Applies every missed local midnight first |
| `bank.deposit_regular` | `{ userId, amount }` | `BankOverviewDto` | Wallet debit, then regular saving credit |
| `bank.withdraw_regular` | `{ userId, amount }` | `BankOverviewDto` | Regular saving debit, then wallet credit |
| `bank.open_fixed` | `{ userId, planId, amount }` | `BankOverviewDto` | Wallet debit, then a fixed deposit with snapshotted terms |
| `bank.borrow_loan` | `{ userId, amount }` | `BankOverviewDto` | Credits the principal to the regular saving |
| `bank.repay_loan` | `{ userId, amount }` | `BankOverviewDto` | Pays arrears first, then outstanding principal |

Every command returns the fresh overview, including the wallet balance, the
plans, the deposits and the active loan. Amounts are whole Kyats greater than
zero.

## Events

None. The wallet emits `wallet:balance_changed` after a committed debit or
credit; the bank adds no second push contract.

## Owned state

| State | Type | Stored in |
| --- | --- | --- |
| Regular saving | `bank_accounts` (`user_id`, `regular_balance`, `last_accrual_day`) | `<app-data>/badda.sqlite3` |
| Fixed deposits | `bank_fixed_deposits` (snapshotted plan terms, value, maturity, status) | `<app-data>/badda.sqlite3` |
| Loans | `bank_loans` (principal, outstanding, rate, arrears, last charge day, status) | `<app-data>/badda.sqlite3` |
| Service handle | `BankHandle = Arc<BankState>` | `app::state::mount` |

A partial unique index on `bank_loans(user_id)` filtered by
`status = 'active'` guarantees at most one active loan per account.

## Rules

1. Interest is lazy and day-by-day: every read or mutation applies every local
   day after `last_accrual_day` in order, then writes the result in one
   transaction. A day already applied is never applied again.
2. Regular saving earns `floor(balance × 5 / 100)` at each local midnight, and
   the interest is added before the next day, so the rate compounds.
3. A fixed deposit snapshots `daily_rate_bps`, `duration_days`, `start_day` and
   `maturity_day` at open. It earns `floor(value × rate / 10000)` daily through
   `maturity_day`; on that day its value moves to the regular saving.
4. The fixed catalogue lives in `domain/fixed_plan.rs`; the first plan is
   `starter` (20 % per day for 7 days). Adding a plan edits the catalogue only.
5. A loan charge is `floor(outstanding × 7 / 100)` at each local midnight. The
   principal is never increased by interest. If the regular saving is short, it
   is taken to zero and the unpaid remainder becomes `arrears`.
6. Regular saving money pays outstanding arrears before any other use. A
   repayment pays arrears first, then the outstanding principal.
7. Borrowing is limited to `100 × regular_balance` at borrow time, and the
   principal is credited to the regular saving. No loan can be opened while an
   active one exists.
8. Wallet money moves before or after the bank write so a failed bank write
   refunds the wallet, and a failed wallet credit restores the bank balance.

## Error codes

| Code | Raised when |
| --- | --- |
| `bank.unknown_plan` | The plan id is not in the catalogue; no money moved |
| `bank.insufficient_savings` | The regular saving cannot cover a withdrawal or repayment |
| `bank.loan_already_active` | A loan is already active |
| `bank.no_active_loan` | Repayment was requested without an active loan |
| `bank.loan_limit_exceeded` | The amount is above `100 × regular_balance` |
| `bank.clock_unavailable` | The local day could not be resolved from the account timezone |
| `auth.account_not_found` | The account behind `userId` no longer exists |
| `auth.validation_failed` | An amount was zero or a repayment exceeded the debt |
| `core.storage_unavailable` | The bank tables or the wallet could not be read or written |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `get_overview.rs`, `deposit_regular.rs`, `withdraw_regular.rs`, `open_fixed.rs`, `borrow_loan.rs`, `repay_loan.rs` — thin adapters |
| `dto/` | `bank_overview_dto.rs`, `requests_dto.rs` — wire shape, camelCase |
| `service/` | `bank_service.rs` — use cases, accrual sequencing, wallet compensation |
| `domain/` | `account.rs`, `fixed_plan.rs`, `deposit.rs`, `loan.rs`, `accrual.rs`, `view.rs`, `ports.rs` — entities, plan catalogue, pure accrual, repository and clock traits; no `tauri`, no SQL, no `std::fs` |
| `infrastructure/` | `database.rs` (connection + tables), `sqlite_bank_repository.rs`, `system_clock.rs` |
| `mod.rs` | façade: `state()`, `register()`, `BankHandle` |

## Not implemented

- No bank event and no midnight timer; the screen refreshes on open and after
  each command.
- No deposit cancellation, plan changes after opening, or multiple active
  loans.
- No tests, no fixtures, no benchmarks.
