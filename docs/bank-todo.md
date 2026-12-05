# Bank — TODO and plan

- **Status:** planned. No bank code, ADR or registration exists yet.
- **Feature pair:** `src/features/bank/` (UI) and `src-tauri/src/features/bank/` (Rust).
- **Source:** User brief of 2026-12-05 and the clarification answers in the same task.
- **Nature of this file:** a working TODO. The binding record will be ADR 0025 once the
  implementation task starts. This file does not override `AGENTS.md`,
  `docs/PROJECT_SPECIFICATION.md` or `docs/PROJECT_STRUCTURE.md`.
- **Deferred by the User:** do not develop, scaffold or register anything yet.

---

## 1. Goal

A bank that gives the player three money activities on real local calendar days:

1. **Regular saving** — deposit and withdraw freely, earn 5 % per day.
2. **Fixed saving** — lock a deposit for a plan duration, earn the plan rate, and
   return principal + interest to the regular saving at maturity.
3. **Loan** — borrow against the regular saving balance, pay 7 % per day on the
   outstanding principal, repay at any time, one loan at a time.

The bank keeps the existing wallet as the only owner of spendable wallet money;
bank balances are a second, bank-owned store that moves money through
`WalletPort`. Dice-style randomness is not involved.

---

## 2. Confirmed requirements

### 2.1 Regular saving

- Deposit moves whole Kyats from the wallet to the regular saving balance.
- Withdraw moves whole Kyats from the regular saving balance to the wallet.
- Interest is **5 % per day**, **compounded daily**.
- Interest is added to the regular saving balance at **local midnight** of every
  real day.
- Accrual is **lazy**: when the bank is read or used after one or more missed
  midnights, the missed days are applied in order, day by day, so compounding is
  preserved.
- The interest is calculated in the core; the UI only sends amounts and renders
  the result.

### 2.2 Fixed saving

- Money is **locked until maturity**; there is no early withdrawal.
- The first plan is **20 % per day for 7 days**.
- At maturity the **principal + interest returns automatically to the regular
  saving balance**.
- The player may hold **multiple fixed deposits** at once.
- Plans are **data components**, not per-plan UI or per-plan business code:
  a plan record describes its id, label, daily rate and duration. New plans can
  be added or dropped by changing the plan catalogue; open deposits keep the
  terms they were opened with.
- A deposit opened under a plan must snapshot the rate and duration so later
  plan edits cannot silently change it.
- Maturity payout is applied lazily on the next bank read or use.

### 2.3 Loan

- The maximum principal is **100 × the regular saving balance at borrow time**
  (the user’s example: regular saving 100 → maximum loan 10,000).
- **Disbursement:** recorded by the User as “loan is paid from the saving
  account”; the working interpretation is that the borrowed principal is
  credited to the **regular saving balance**. (See open question 4.1.)
- **Repayment:** repaid from the **regular saving balance**, partially or in full,
  at any time. No duration limit.
- The outstanding principal is reduced by each repayment.
- **Interest is 7 % per day of the outstanding principal and is deducted from
  the regular saving balance every day.** The principal itself is not increased
  by interest; only repayments reduce it.
- Example supplied by the User: borrow 100 → 7 is deducted from regular saving
  each day; repay 20 → outstanding becomes 80 → daily charge becomes 7 % of 80;
  continue until fully repaid.
- **One active loan only.** A new loan cannot be taken until the previous one is
  fully repaid.
- With no regular saving balance, the maximum principal is 0 and no loan can be
  taken.
- Interest recalculation happens on the remaining outstanding principal after
  each partial repayment.

### 2.4 Time

- The bank uses **real local days**, not in-game days.
- Interest and loan charges apply at **local midnight**.
- All accrual is lazy and repeated for every missed midnight.

---

## 3. Open questions that must be answered before code

1. **Loan disbursement target.** The answer “loan is paid from the saving
   account” is ambiguous. Confirm whether the borrowed principal is credited to
   the **regular saving balance** (current assumption) or to the **wallet**.
2. **Loan charge with insufficient regular saving.** What happens when the
   regular saving balance cannot cover the daily 7 % charge?
   - skip the charge and leave the loan unchanged,
   - take the balance to zero and carry the unpaid interest as arrears,
   - add the unpaid charge to the outstanding principal (interest compounds as
     debt),
   - or another rule.
   This also decides whether the player can withdraw regular saving to zero to
   avoid the loan charge.
3. **Fixed-saving interest shape.** Is “20 % per day for 7 days” compounded
   daily on the deposit (like regular saving), or simple 20 % × 7 days on the
   principal? The current assumption is daily compounding, but it is not
   confirmed.
4. **Local time implementation.** Rust `std` has no local timezone/calendar.
   Options:
   - add a timezone-capable crate (`chrono` or `time`) — a new dependency needs
     the User’s approval (AGENTS §9),
   - use UTC midnight only,
   - pass the local day boundary from the UI (makes the UI time-authoritative).
   Recommendation to decide in ADR 0025; no dependency has been added.
5. **Clock changes.** How should a manual clock change, DST, or a backward clock
   affect already-applied days? Proposed: never apply a day twice; a backward
   clock only delays the next boundary.
6. **Fixed deposit limits.** Minimum deposit, maximum deposit and whether the
   deposit must come from the wallet or the regular saving balance. Proposed:
   wallet → fixed deposit, whole Kyats, amount > 0.
7. **Fixed maturity destination if the regular account is missing.** It is
   created on demand; no action needed.
8. **Regular saving limits.** Confirm there is no cap and no minimum beyond a
   whole amount greater than zero.
9. **Loan while regular saving moves.** Confirm that deposits and withdrawals
   remain allowed while a loan is active, subject to the answer to question 2.
10. **Rounding.** Proposed: floor all interest and the 100× limit to whole
    Kyats, matching the existing wallet and dice integer rules.
11. **UI refresh at midnight.** The bank screen can refresh on open, after every
    action and on a timer. Decide whether to add a midnight refresh or only
    refresh lazily on interaction.

---

## 4. Proposed architecture (to be fixed in ADR 0025)

### 4.1 Backend layers

```
src-tauri/src/features/bank/
├─ commands/        get_overview, deposit_regular, withdraw_regular,
│                   open_fixed, borrow_loan, repay_loan
├─ dto/             camelCase wire types; no domain types on the wire
├─ service/         one use case per command; wallet + bank transfers
├─ domain/          accounts, fixed plans, deposits, loan, invariants,
│                   repository traits, lazy-accrual pure functions
├─ infrastructure/  SQLite repository, system-clock adapter
├─ mod.rs           BankState / BankHandle, state(), register()
└─ README.md
```

- Money mutations go through `WalletPort` (`spend`, `credit`) where wallet money
  moves; the bank never writes `wallet_balances`.
- Bank balances live in tables owned by the bank feature, created with
  `CREATE TABLE IF NOT EXISTS` in the bank’s `infrastructure/database.rs`, like
  wallet and skills; the shared migration version is not written.
- Accrual functions stay in `domain/`; the service only sequences them and the
  repository persists the resulting state.

### 4.2 Proposed tables

| Table | Purpose |
| --- | --- |
| `bank_accounts` | One regular saving balance per user, plus the last applied local day |
| `bank_fixed_plans` | Optional seeded catalogue; or plans stay static in Rust data |
| `bank_fixed_deposits` | One row per deposit: user, plan snapshot, principal, rate, start day, maturity day, status |
| `bank_loans` | One row per loan: user, original principal, outstanding principal, daily rate, start day, last charge day, status |

Exact columns, checks and indices are an ADR 0025 item.

### 4.3 Money-flow and atomicity rules to design

- Deposit: wallet `spend` → bank regular credit. A bank write failure must refund
  the wallet through `credit` (same failure pattern as market/skills).
- Withdraw: bank regular debit → wallet `credit`. A wallet credit failure must
  restore the bank balance.
- Fixed open: wallet `spend` → fixed deposit row. A row failure refunds the
  wallet.
- Fixed maturity: move principal + accrued interest from the fixed deposit to
  the regular saving, then mark the deposit matured.
- Loan borrow: confirm the disbursement target, then credit it once.
- Loan repay: debit the repayment source, reduce the outstanding principal.
- Daily charges: applied in one transaction per user so a partial day cannot be
  written.
- Every command returns the fresh bank overview so the UI does not guess state.

### 4.4 Fixed plans as components

- A plan is described by data only: `id`, `label`, `daily_rate_bps`,
  `duration_days`, and optionally display copy.
- The overview returns the currently offered plans.
- A deposit stores the plan id **and** a snapshot of rate/duration at open.
- Removing a plan stops new deposits; it does not alter existing deposits.
- The UI renders plan cards from the returned list, with no plan-specific
  branches.

### 4.5 Draft IPC contract

| Kind | Id | Request | Result (draft) |
| --- | --- | --- | --- |
| command | `bank.get_overview` | `{ userId }` | regular balance, fixed plans, open deposits, active loan, next accrual |
| command | `bank.deposit_regular` | `{ userId, amount }` | overview |
| command | `bank.withdraw_regular` | `{ userId, amount }` | overview |
| command | `bank.open_fixed` | `{ userId, planId, amount }` | overview |
| command | `bank.borrow_loan` | `{ userId, amount }` | overview |
| command | `bank.repay_loan` | `{ userId, amount }` | overview |
| event | — | none proposed | wallet already emits `wallet:balance_changed` |

The exact request/response fields are fixed in the ADR before code. Every
command answers the existing `{ ok, data } / { ok: false, error }` envelope.

### 4.6 Frontend plan

- Sidebar entry `Bank` with a `lucide-react` icon; route id `bank`; shell chrome.
- One screen with three sections, or three tabs:
  - **Regular** — balance, deposit form, withdraw form, next interest note.
  - **Fixed** — plan cards from the catalogue, open-deposit form, list of
    deposits with principal, maturity and status.
  - **Loan** — current outstanding, daily charge, borrow form (max shown),
    repay form, “one active loan” note.
- Presentation components only render props; a `useBank` hook owns loading and
  command sequencing; `api/client.ts` is the only `invoke` caller.
- Amount inputs are whole Kyats and clamp at zero.
- The screen refreshes after each command and on open; whether a midnight timer
  is added is open question 11.
- Errors use the existing Ding notification pattern where a primary action is
  asynchronous, or inline text where the form stays open.

### 4.7 Registration points (when implementation starts)

1. `src/types/navigation.ts` — add `bank` to `AppRouteId`.
2. `src/app/router/index.ts` — register the `BankScreen` route.
3. `src/app/shell/AppShell.tsx` — add the sidebar entry.
4. `src-tauri/src/features/mod.rs` — `pub mod bank;` and `bank::register(...)`.
5. `src-tauri/src/app/state/mod.rs` — mount `BankHandle` with the wallet port.
6. `src-tauri/src/app/ipc/mod.rs` — aggregate the bank commands.
7. `docs/adr/README.md` — add ADR 0025.
8. `docs/PROJECT_SPECIFICATION.md` — add the bank decision (D41) and update the
   wallet-caller rows (D33/D34) for bank deposits, withdrawals and loan flows.
9. `src/features/bank/README.md` and `src-tauri/src/features/bank/README.md`.

### 4.8 ADR 0025 must settle

- The local-day model and timezone source.
- The exact interest formulas and rounding.
- Fixed-plan snapshotting and maturity.
- Loan disbursement, daily charge, insufficient-savings behaviour and repayment.
- The bank’s table shapes and money-flow refund rules.
- The command contract and whether any event is added.

---

## 5. Implementation checklist (after the User assigns the build)

1. Answer section 3 and approve ADR 0025.
2. Backend: domain → infrastructure → service → dto → commands → `mod.rs`.
3. Register state, commands and module.
4. Frontend: api → model → hooks → components → `index.ts` → README.
5. Register route, sidebar entry and navigation id.
6. Update the ADR index and the specification; leave `docs/ITERATIONS.md` and
   `docs/PROJECT_STRUCTURE.md` for the commit task.
7. User verifies the build, flows and UI. The agent runs nothing.

## 6. Explicit non-goals for now

- No code, folders, ADR, registration, migration, dependency or UI in this task.
- No interest calculation engine yet.
- No bank history/ledger UI beyond the current balances and deposits.
- No transfers between fixed deposits, no early withdrawal, no multiple loans.
- No credit score, loan rejection rules, overdraft or negative balances.

## 7. Risk notes to keep in mind for the design

- The fixed plan is extremely profitable (20 %/day for 7 days); the plan style
  must allow tuning it down later without breaking open deposits.
- A 100× loan against savings plus 7 %/day deducted from savings can drain the
  regular account quickly; the insufficient-savings rule is the most important
  open decision.
- Lazy day application must never apply a day twice and must not lose days when
  the app is closed for a long time.
- All money must stay integer whole Kyats; no floating-point balances.
