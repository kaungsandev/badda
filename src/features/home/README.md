# Feature — `home` (UI)

## Responsibility

The application's home screen. The assigned scope is the screen frame only:
the content area is intentionally empty. The navigation sidebar is not part of
this feature — it belongs to `src/app/shell/AppShell.tsx`.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `HomeScreen` | React component | `src/app/router/index.ts` |

`HomeScreen` takes no props: it does not navigate and reads no shared state.

## Commands and events

| Kind | Id | Status |
| --- | --- | --- |
| command | — | none; the feature does not call `invoke` |
| event | — | none; the feature does not subscribe to events |

## Owned state

None. The screen is stateless.

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `HomeScreen.tsx` — empty content area |
| `hooks/` | empty (`.gitkeep`) |
| `model/` | empty (`.gitkeep`) |
| `lib/` | empty (`.gitkeep`) |
| `api/` | empty (`.gitkeep`) |
| `__tests__/` | empty (`.gitkeep`) — populated only when tests are requested |

## Not implemented

- No home content: no stats, no lists, no cards, no widgets.
- No IPC command or event, no persistence.
