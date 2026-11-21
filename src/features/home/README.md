# Feature — `home` (UI)

## Responsibility

The application's home screen. It shows the available part-time work; "Take
Job" starts a cafe shift for the signed-in player and opens the cafe in place of
the Home content. The shift belongs to the cafe feature and the Rust core, so
returning to Home does not end it. The navigation sidebar is not part of this
feature — it belongs to `src/app/shell/AppShell.tsx`.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `HomeScreen` | React component | `src/app/router/index.ts` |

`HomeScreen` takes `ScreenProps` from `src/types/navigation.ts`. It reads
`user` to start a shift for that account and passes `user.id` to the cafe
screen; it does not navigate. With no signed-in player the job button is
disabled, because a shift must have an owner for its payout.

## Commands and events

None. The feature calls no command and subscribes to no event; the embedded
cafe screen owns its own gateway.

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| `isCafeOpen` — whether the cafe screen replaces the Home content | `HomeScreen` | while Home is mounted |

Not persisted. The shift itself is state of the cafe feature.

## Cross-feature dependency

Home consumes `CafeScreen` from `src/features/cafe/index.ts` only. No other file
of that feature is imported, and the cafe feature does not know about Home. The
signed-in account comes from `ScreenProps`; Home does not read the wallet.

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `HomeScreen.tsx` — part-time work widget and cafe mount point |
| `hooks/` | empty (`.gitkeep`) |
| `model/` | empty (`.gitkeep`) |
| `lib/` | empty (`.gitkeep`) |
| `api/` | empty (`.gitkeep`) |
| `__tests__/` | empty (`.gitkeep`) — populated only when tests are requested |

## Not implemented

- No other widget, no statistics, no list, no persistence.
- No IPC command or event of its own.
