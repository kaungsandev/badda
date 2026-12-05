# Feature — `bank` (UI)

## Responsibility

Presents the player's regular saving, fixed deposits and loan, and lets the
signed-in player move whole Kyats between the wallet and the bank (ADR 0025).
The screen renders the overview the Rust core returns; it never computes an
interest amount, a loan charge or the borrow limit.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `BankScreen` | React component | `src/app/router/index.ts` |

No other file in this folder is importable from outside the feature.

## Commands and events

`api/client.ts` is the only file in this feature that calls `invoke`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `bank.get_overview` | `{ request: { userId } }` | `{ ok: true, data: BankOverviewDto }` |
| command | `bank.deposit_regular` | `{ request: { userId, amount } }` | `{ ok: true, data: BankOverviewDto }` |
| command | `bank.withdraw_regular` | `{ request: { userId, amount } }` | `{ ok: true, data: BankOverviewDto }` |
| command | `bank.open_fixed` | `{ request: { userId, planId, amount } }` | `{ ok: true, data: BankOverviewDto }` |
| command | `bank.borrow_loan` | `{ request: { userId, amount } }` | `{ ok: true, data: BankOverviewDto }` |
| command | `bank.repay_loan` | `{ request: { userId, amount } }` | `{ ok: true, data: BankOverviewDto }` |
| event | — | none | — |

No bank event exists. The wallet emits `wallet:balance_changed` after a debit or
credit; the bank screen refreshes from each command result.

## DTO mirror

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0025):

| Type | Rust source |
| --- | --- |
| `FixedPlanDto`, `FixedDepositDto`, `LoanDto`, `BankOverviewDto` | `dto/bank_overview_dto.rs` |
| `UserRequestDto`, `AmountRequestDto`, `OpenFixedRequestDto` | `dto/requests_dto.rs` |

`BankOverviewDto` carries `timezone`, `today`, `regularBalance`,
`walletBalance`, `dailyInterest`, `loanLimit`, `plans`, `deposits` and `loan`.
`status` travels as `open` or `matured`; the loan `status` is not sent because
the field is `null` when no loan is active.

## Error codes

| Code | Meaning |
| --- | --- |
| `bank.unknown_plan` | The fixed plan is not in the catalogue; no money moved |
| `bank.insufficient_savings` | The regular saving cannot cover the request |
| `bank.loan_already_active` | The account already has an active loan |
| `bank.no_active_loan` | No loan is active to repay |
| `bank.loan_limit_exceeded` | The requested loan is above the limit |
| `bank.clock_unavailable` | The local day could not be resolved |
| `auth.account_not_found` | The account no longer exists |
| `auth.validation_failed` | An amount was zero or a field rule failed |
| `wallet.insufficient_funds` | The wallet cannot cover a deposit |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| Loaded overview | `hooks/useBank.ts` (local React state) | the mounted screen |
| Amount boxes per section | `components/BankScreen.tsx` (local React state) | the mounted screen |
| Pending action and last failure | `hooks/useBank.ts` (local React state) | the mounted screen |

No Zustand slice is created: the bank overview is server-owned and nothing
outside the screen reads it after the screen unmounts.

## Rules

| Rule | Where |
| --- | --- |
| Amounts are whole Kyats greater than zero; a malformed box contributes zero | `model/amount.ts` (mirrored in Rust `service/bank_service.rs`) |
| The screen asks the core on mount and after every action; there is no midnight timer | `hooks/useBank.ts` |
| One command runs at a time; controls disable while a command is in flight | `hooks/useBank.ts`, `components/BankScreen.tsx` |
| Interest, loan charge and borrow limit are displayed from the overview, never calculated | `components/BankScreen.tsx` |
| Fixed plans and deposits render whatever the overview returns; no plan id is hard-coded | `components/BankScreen.tsx` |
| Success and failure of an action use Ding notifications; the last failure is also shown inline | `hooks/useBank.ts`, `components/BankScreen.tsx` |
| A deposit opened from the wallet names the plan terms shown by the core | `components/BankScreen.tsx` |

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `BankScreen.tsx` — summary, regular saving, fixed plans/deposits and loan |
| `hooks/` | `useBank.ts` — load, one-at-a-time command sequencing, notifications |
| `api/` | `types.ts` (DTO mirror), `client.ts` (command wrappers and DTO → view mapping) |
| `model/` | `types.ts` (view types), `amount.ts`, `failure.ts` |
| `lib/` | `format.ts`, `notifications.ts` |
| `index.ts` | exports `BankScreen` |

## Not implemented

- No deposit cancellation, no plan editor for the player, no loan history.
- No midnight timer; the overview is refreshed on open and after each command.
- No tests, no fixtures.
