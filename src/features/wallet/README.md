# Feature — `wallet` (UI)

## Responsibility

Shows the signed-in player's money in the sidebar, below the profile. The balance
is owned by the Rust core (`src-tauri/src/features/wallet/`); this folder reads it
once and keeps it live from the `wallet:balance_changed` event.

The UI never writes a balance. There is no top-up, spend or transfer control.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `WalletBalance` | React component | `src/app/shell/AppShell.tsx` |

`WalletBalance` takes `userId`. It does not navigate and reads no route state.

## Commands and events

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `wallet.get_balance` | `{ request: { userId } }` | `{ ok: true, data: BalanceDto }` |
| event | `wallet:balance_changed` | `{ userId, balance }` | emitted after the core credits a wallet |

The event id and payload are mirrored in `src/lib/events/index.ts`, next to the
Rust declaration in `core/events.rs`.

## Gateway

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0003).

| Module | Responsibility |
| --- | --- |
| `api/client.ts` | The only `invoke` call of the feature: `getBalance(userId)` maps `BalanceDto` → `Wallet` |
| `api/events.ts` | The only event subscription: `onBalanceChanged(userId, handler)` resolves to the unlisten function and ignores other accounts |

## Model

| Type | Meaning |
| --- | --- |
| `Wallet` | One account and its balance in whole game units |

## Display

| Situation | What is rendered |
| --- | --- |
| Balance known | Label and the amount with thousands separators |
| Balance not read yet, or the read failed | `—`, never a wrong `0` |
| A credit arrives | The new balance replaces the old one |

The sidebar row is present only when the shell has a signed-in player.

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| The last known balance | `hooks/useWalletBalance.ts` | while the sidebar is mounted |

The hook reads once on mount and then replaces the value from the event. A failed
read leaves the previous value in place; the next event or mount reads again.

## Layers

| Layer | Files |
| --- | --- |
| `api/` | `types.ts` (DTO mirror), `client.ts` (read), `events.ts` (subscription) |
| `model/` | `types.ts` |
| `lib/` | `format.ts` (amount formatting) |
| `hooks/` | `useWalletBalance.ts` |
| `components/` | `WalletBalance.tsx` |
| `index.ts` | exports `WalletBalance` |

## Not implemented

- No spending, top-up, transfer or history.
- No balance on Home or on the cafe screen.
- No tests.
