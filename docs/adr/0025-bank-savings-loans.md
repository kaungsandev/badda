# ADR 0025 — Bank: regular saving, fixed saving and loans

- **Status:** accepted
- **Date:** 2026-12-05
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The game needs a bank where the player keeps money over real calendar days. The
wallet (ADR 0015, ADR 0016, ADR 0022) is the only owner of spendable money, and
it has no notion of a day or a timezone. The bank needs a second, bank-owned
balance that grows at local midnight, a locked deposit with a maturity date, and
a loan whose daily interest is taken from the regular saving.

Rust `std` has no local calendar or IANA timezone data. The player selects an
IANA timezone when the account is created, so the day boundary is a property of
the account, not of the machine running the window. The existing account table
has no timezone column.

Without a decision the following are ambiguous: which clock decides a day, how a
closed application catches up, how a fixed plan is snapshotted, what happens when
a loan charge cannot be covered, and which layer owns money mutation.

## Decision

1. Add a backend `bank` feature with the mandatory layers and a UI `bank`
   feature. The bank owns `bank_accounts`, `bank_fixed_deposits` and
   `bank_loans`; it never writes `wallet_balances`.
2. Money moves between the wallet and the bank only through `WalletPort`
   (`spend`, `credit`, `balance`). The bank stores its own balances as whole
   Kyats in `INTEGER` columns with `CHECK (value >= 0)`.
3. Add `chrono` and `chrono-tz` as direct Rust dependencies. The bank's
   `Clock` port answers the current `NaiveDate` in the account's IANA timezone;
   `SystemClock` reads `Utc::now()` and converts it with `chrono_tz::Tz`.
4. The account timezone is an IANA zone name stored on the `users` row. Add
   migration `0002_add_user_timezone.sql` with `TEXT NOT NULL DEFAULT 'UTC'`;
   registration requires a valid zone, sign-in returns it, and
   `AuthPort::timezone(user_id)` exposes it to the bank.
5. Accrual is lazy and day-by-day. Every bank read or mutation loads the state,
   computes the current local date, applies every missing day from
   `last_accrual_day + 1` through today in order, and writes the result in one
   SQLite transaction. A day that has already been applied is never applied
   again; a backward clock applies no day and takes no new charge.
6. Regular saving earns `floor(balance × 5 / 100)` at each local midnight and
   the result is added to the balance before the next day, so the rate
   compounds daily.
7. A fixed deposit stores `plan_id`, `plan_label`, `principal`, `daily_rate_bps`,
   `duration_days`, `start_day`, `maturity_day`, `last_applied_day`, `value` and
   `status`. It snapshots the plan terms at open, so later catalogue edits never
   change an open deposit. It earns `floor(value × daily_rate_bps / 10000)` each
   day up to and including `maturity_day`; on that day its value is added to the
   regular saving and the deposit becomes `matured`.
8. The fixed plan catalogue is static data in `bank/domain`:
   `id`, `label`, `daily_rate_bps`, `duration_days`. The catalogue starts with
   `starter` — `20 %` per day for `7` days. New plans are added by editing the
   catalogue only.
9. A loan stores `principal`, `outstanding`, `daily_rate_bps`, `arrears`,
   `start_day`, `last_charge_day` and `status`. At most one loan per user is
   `active`, enforced by a partial unique index.
10. The borrow limit is `100 × regular_balance` at borrow time. The borrowed
    principal is credited to the regular saving. The loan starts with
    `last_charge_day = start_day`, so no charge is taken on the borrow day.
11. Each local midnight a loan charge of
    `floor(outstanding × 7 / 100)` is taken from the regular saving. The
    outstanding principal is never increased by interest. If the balance cannot
    cover the charge, the regular saving is taken to zero and the unpaid
    remainder is added to `arrears`.
12. When the regular saving holds money and `arrears` is positive, the arrears
    are paid from the regular saving before any other use of that money. This
    happens on every read and after every credit, so a player cannot withdraw
    around an unpaid charge.
13. A repayment is taken from the regular saving, pays `arrears` first and then
    reduces `outstanding`; the loan becomes `repaid` when both reach zero. A new
    loan cannot be opened while an `active` loan remains.
14. Deposit, withdrawal and fixed opening move wallet money first or last so a
    failed bank write refunds the wallet, and a failed wallet credit restores
    the bank balance. Every command answers the fresh overview.
15. The command contract is `bank.get_overview`, `bank.deposit_regular`,
    `bank.withdraw_regular`, `bank.open_fixed`, `bank.borrow_loan` and
    `bank.repay_loan`. Each command returns `BankOverviewDto`. No bank event is
    added; the wallet already emits `wallet:balance_changed` after a spend or
    credit, and the screen refreshes from each command result.
16. All amounts are whole Kyats greater than zero. Interest, loan charges and
    the borrow limit use integer division and round down. No cap or minimum is
    added beyond that.

## Consequences

**Positive**
- The bank keeps one owner for each balance: the wallet for spendable money, the
  bank for saving and debt.
- Day handling is deterministic, testable by reading the pure accrual function,
  and independent of the machine clock once the account timezone is stored.
- Fixed plans are data, so tuning a plan never rewrites an open deposit.

**Negative**
- The bank needs two new Rust dependencies and an account migration.
- A long absence runs one iteration per missed local day; the cost grows with
  the time the application was closed.
- The wallet and the bank are separate SQLite writers, so a cross-store failure
  needs an explicit refund or restore path rather than one transaction.
- Matured deposit rows are kept so the UI can show their status; the table grows
  by one row per opened deposit.

## Rules enforced

1. `src-tauri/src/features/bank/domain/` imports no `tauri`, no SQL, no
   `std::fs` and no `infrastructure/`, `service/` or `commands/` module.
2. `src-tauri/src/features/bank/infrastructure/` is the only place under the bank
   feature that contains SQL or opens the SQLite file.
3. The bank writes `bank_accounts`, `bank_fixed_deposits` and `bank_loans` only;
   `wallet_balances` is written only through `WalletPort`.
4. Regular interest is `balance * 500 / 10_000`, fixed interest is
   `value * daily_rate_bps / 10_000`, and the loan charge is
   `outstanding * 700 / 10_000`, all with integer division.
5. `accrue` applies days from `last_accrual_day + 1` to today in order and never
   applies a day when `today <= last_accrual_day`.
6. A fixed deposit stores its rate and duration at open, and the overview reads
   them from the deposit row, not from the current plan catalogue.
7. At most one `active` loan exists per user; `bank_loans` carries a partial
   unique index on `user_id` filtered by `status = 'active'`.
8. The loan charge reduces `outstanding` only through a repayment; the charge
   writes `arrears` when the regular saving is short.
9. Every command returns the existing `{ ok, data } / { ok: false, error }`
   envelope, and the bank adds no event id.
10. The UI calls `invoke` only inside `src/features/bank/api/` and never
    computes interest, a charge or the borrow limit.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Use UTC midnight only | The requirement is real local days; UTC would shift the boundary for most players. |
| Let the UI send the local day | The UI would become the time authority and a different window could apply a different day. |
| Apply simple interest on the fixed principal | The confirmed shape is daily compounding, matching the regular saving model. |
| Add unpaid loan interest to the principal | The requirement keeps the principal fixed; unpaid interest is tracked as arrears instead. |
| Fund fixed deposits from the regular saving | The confirmed source is the wallet; the regular saving is the accrual account. |
| Emit a bank event | Every command already returns the fresh overview; a second push contract has no second listener. |
