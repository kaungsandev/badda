# Feature — `auth` (UI)

## Responsibility

The application start page. It lists the accounts that already exist on this
machine, collects a username, a password and — for a new account — an IANA timezone,
applies the credential rules locally, and keeps the submit control disabled
until the fields pass. A valid submit calls the Rust core, and a verified or
freshly created account is handed to the composition root, which moves to the
Home screen.

The feature also owns the UI-side gateway for the account commands.

## Public surface

`index.ts` exports exactly:

| Export | Kind | Consumer |
| --- | --- | --- |
| `AuthScreen` | React component | `src/app/router/index.ts` |

No other file in this folder is importable from outside the feature. The `api/`
gateway is internal to the feature.

`AuthScreen` takes `ScreenProps` from `src/types/navigation.ts`: it receives
`onAuthenticated` and hands the account to it. The same props carry the signed-in
`user` for the shell screens; this screen ignores it and holds no session. It
does not import the route registry.

## Commands and events

The commands exist in the Rust core (see `src-tauri/src/features/auth/README.md`).
They are mirrored by `api/types.ts` and wrapped by `api/client.ts`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `auth.list_users` | none | `{ ok: true, data: UserDto[] }` |
| command | `auth.delete_user` | `{ request: { userId } }` | `{ ok: true, data: { userId } }` |
| command | `auth.register_user` | `{ request: { username, password, timezone } }` | `{ ok: true, data: UserDto }` |
| command | `auth.sign_in` | `{ request: { username, password } }` | `{ ok: true, data: UserDto }` |
| event | — | none | — |

`UserDto` is `{ id: string; username: string; timezone: string }`;
`api/client.ts` maps it to the `SignedInUser` projection in
`src/types/session.ts`. The timezone is an IANA zone name selected when the
account is created (ADR 0025). No filesystem path and no password material
crosses the boundary.

## Error codes

Failures arrive as `{ ok: false, error: { code, message, detail } }` and are
thrown as `IpcError` by `src/lib/ipc`. The UI shows `message` verbatim
(`model/failure.ts`) instead of branching on `code`.

| Code | Meaning |
| --- | --- |
| `auth.validation_failed` | A field rule failed; `detail` names the field |
| `auth.username_taken` | The username already belongs to an account |
| `auth.invalid_credentials` | Unknown username or wrong password |
| `auth.account_not_found` | The account behind a bank request no longer exists |
| `auth.password_hashing_failed` | The password could not be hashed or verified |
| `auth.game_folder_unavailable` | The account folder could not be prepared |
| `auth.user_deletion_failed` | The account row or game folder could not be deleted |
| `core.storage_unavailable` | The local database is unavailable |
| `core.window_unavailable` | The window could not be created (boot only) |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| Account directory (id, username and timezone) | `hooks/useUserDirectory.ts` (local React state) | the mounted screen; re-read on every mount |
| Typed username, typed password, selected timezone, touched fields | `hooks/useCredentialsForm.ts` (local React state) | the mounted screen |
| Submission in flight, last failure | `hooks/useStartAuthentication.ts` (local React state) | the mounted screen |

No Zustand slice is created: nothing outside the screen reads this state, and
the signed-in account is owned by the composition root, not by the feature.

## Rules

| Rule | Where |
| --- | --- |
| Username must be non-empty after trimming | `model/validation.ts` (mirrored in Rust `domain/username.rs`) |
| Password must be at least 8 characters | `model/validation.ts` (mirrored in Rust `domain/password.rs`) |
| A new account requires a timezone; the list comes from the runtime's IANA zones and the detected zone is the initial choice | `model/timezone.ts`, `components/AuthScreen.tsx` (mirrored in Rust `domain/timezone.rs`) |
| An error is shown only for a field the player has left | `hooks/useCredentialsForm.ts` |
| A typed username that matches a listed account runs `auth.sign_in`; anything else runs `auth.register_user` | `hooks/useStartAuthentication.ts` |
| Selecting a listed account fills the username, clears the password, and moves focus to the password field | `components/AuthScreen.tsx`, `hooks/useStartAuthentication.ts` |
| The submit control stays disabled while the form is invalid, the directory is loading, or a submission is in flight | `hooks/useStartAuthentication.ts` |
| The primary Continue action displays a decorative icon beside its label | `components/AuthScreen.tsx` (ADR 0008) |
| Continue and confirmed account deletion show Ding loading, success, and failure notifications; command outcomes are not duplicated inline | `hooks/useStartAuthentication.ts`, `app/App.tsx` (ADR 0011, ADR 0012) |
| Form validation errors remain inline | `components/AuthScreen.tsx` (ADR 0011) |
| The account row is a full-width `Button` (`aria-pressed` reflects the selection) with an initial avatar and a trailing `ChevronRight`; both glyphs are `aria-hidden` | `components/AuthScreen.tsx` (ADR 0008) |
| Account deletion requires confirmation and attempts to remove the account row and game folder independently; successful deletion removes the account from the mounted directory | `components/AuthScreen.tsx`, `components/DeleteUserDialog.tsx`, `hooks/useStartAuthentication.ts`, `hooks/useUserDirectory.ts` (ADR 0010) |
| The password visibility button toggles the field between masked and visible text, with an accessible label and pressed state | `components/AuthScreen.tsx` |
| The browser-provided password reveal control is hidden so only the app's visibility button appears | `components/AuthScreen.css` |
| An account-directory load failure is announced through `role="alert"` | `components/AuthScreen.tsx` |

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `AuthScreen.tsx`, `DeleteUserDialog.tsx` — presentation |
| `hooks/` | `useStartAuthentication.ts` (application service), `useUserDirectory.ts` (directory load and deletion), `useCredentialsForm.ts` (form state + derived validation); no JSX |
| `model/` | `types.ts`, `validation.ts`, `timezone.ts`, `failure.ts` — pure, framework-free |
| `api/` | `types.ts` (DTO mirror), `client.ts` (command ids, `invokeCommand`, DTO → `SignedInUser`) |
| `lib/` | `notifications.ts` — feature-local Ding action notification wrapper |
| `__tests__/` | empty (`.gitkeep`) — populated only when tests are requested |

## Not implemented

- No session, no persistence of who is active: the projection lives in
  `src/app/App.tsx` for the lifetime of the window.
- The password field reserves `pr-10` so its caret does not sit under the
  visibility button.
- No password change, no "remember me", no recovery.
