# Feature — `auth` (Rust)

## Responsibility

Owns local player accounts (ADR 0007): creating an account, verifying one, and
preparing the game folder that belongs to it. Accounts live in SQLite inside
the OS application data directory; no network, no server.

```
<app-data>/badda.sqlite3        accounts (id, username, password_hash, timezone, created_at)
<app-data>/users/<uuid>/        one game-data folder per account
```

`<app-data>` is the Tauri application data directory for the identifier
`com.badda.app`.

## Public surface

| Export | Kind | Consumer |
| --- | --- | --- |
| `commands::list_users::list_users` | Tauri command | `app::ipc` |
| `commands::delete_user::delete_user` | Tauri command | `app::ipc` |
| `commands::register_user::register_user` | Tauri command | `app::ipc` |
| `commands::sign_in::sign_in` | Tauri command | `app::ipc` |
| `dto::CredentialsDto`, `dto::DeleteUserRequestDto`, `dto::DeletedUserDto`, `dto::RegisterRequestDto`, `dto::UserDto` | wire types | `commands`, TS mirror |
| `state(app)` | constructor | `app::state::mount` |
| `register(builder)` | builder hook | `features::register` |

`AuthState` implements `core::traits::AuthPort` and is mounted as
`Arc<dyn AuthPort>`; commands never import `features::auth` internals. The port
also answers `timezone(user_id)` for the bank (ADR 0025).

## Commands

| Id | Request | Response |
| --- | --- | --- |
| `auth.list_users` | none | `{ ok: true, data: [{ id, username, timezone }] }` |
| `auth.delete_user` | `{ request: { userId } }` | `{ ok: true, data: { userId } }` |
| `auth.register_user` | `{ request: { username, password, timezone } }` | `{ ok: true, data: { id, username, timezone } }` |
| `auth.sign_in` | `{ request: { username, password } }` | `{ ok: true, data: { id, username, timezone } }` |

`auth.list_users` answers every stored account ordered by username
(`ORDER BY username ASC` in `infrastructure/sqlite_user_repository.rs`). It
carries identity, display name and timezone only: no hash, no folder path. The
list is read-only and raises no error code of its own; an unreadable table
surfaces as `core.storage_unavailable`.

`auth.delete_user` attempts to remove both the account row and its UUID-named
game folder, even if one removal fails. It has no compensation or undo path;
either failure returns `auth.user_deletion_failed`.

Events: none — all four intents are request/response.

All four commands are `async` and answer `core::error::CommandOutcome<T>`, i.e.
`Result<CommandResponse<T>, tauri::ipc::InvokeError>`. Tauri requires an async
command with a borrowed argument to return a `Result`; the envelope already
carries the failure case, so a command always answers `Ok`. The handler lists
each command by the path of the module that defines it
(`commands::register_user::register_user`), because `generate_handler!` resolves
the hidden helper macros next to the function.

## Error codes

| Code | Raised when |
| --- | --- |
| `auth.validation_failed` | Username empty after trimming, password shorter than 8 characters, or an empty/unknown timezone (`detail` names the field) |
| `auth.username_taken` | The `UNIQUE` constraint on `users.username` rejects the insert |
| `auth.invalid_credentials` | No account with that username, or the password does not verify |
| `auth.account_not_found` | `AuthPort::timezone` was asked for an account id that no longer exists |
| `auth.password_hashing_failed` | Argon2id could not hash, or a stored PHC string is malformed |
| `auth.game_folder_unavailable` | The account folder could not be created or cleaned up |
| `auth.user_deletion_failed` | The account row or game folder could not be deleted |
| `core.storage_unavailable` | SQLite could not be opened, read, written or migrated |

## Rules

| Rule | Where |
| --- | --- |
| Username is trimmed and must be non-empty | `domain/username.rs` |
| Password is at least 8 UTF-16 code units | `domain/password.rs` |
| Username uniqueness is decided by the database constraint | `migrations/0001_create_users.sql`, `infrastructure/sqlite_user_repository.rs` |
| Identity is a UUID v4 generated per account | `core/ids.rs` |
| The account timezone is an IANA zone name, selected at registration and stored on the row | `domain/timezone.rs`, `migrations/0002_add_user_timezone.sql` |
| Only the Argon2id PHC string is stored | `infrastructure/argon2_password_hasher.rs` |
| Folder path is `<app-data>/users/<uuid>`, never the username | `infrastructure/user_game_folders.rs` |
| A failed folder creation removes the row and any partial folder | `service/auth_service.rs` |
| Listing returns every account ordered by username, without credential material | `infrastructure/sqlite_user_repository.rs` |
| Account deletion attempts both row removal and folder removal, requires confirmation in the UI, and cannot be undone | `service/auth_service.rs`, `infrastructure/`, UI account directory (ADR 0010) |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `list_users.rs`, `delete_user.rs`, `register_user.rs`, `sign_in.rs` — deserialise, one service call, map to DTO |
| `dto/` | `credentials_dto.rs`, `delete_user_dto.rs`, `register_request_dto.rs`, `user_dto.rs` — source of truth for the wire shape |
| `service/` | `auth_service.rs` — registration, sign-in, listing, timezone lookup, account deletion and registration rollback |
| `domain/` | `user.rs`, `username.rs`, `password.rs`, `password_hash.rs`, `timezone.rs`, `ports.rs` — entities, value objects, traits; no `rusqlite`, no `argon2`, no `std::fs`, no `tauri` |
| `infrastructure/` | `database.rs` (open + migrations), `sqlite_user_repository.rs`, `argon2_password_hasher.rs`, `user_game_folders.rs` |
| `mod.rs` | façade: `state()`, `register()`, `AuthPort` implementation |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| One SQLite connection behind a mutex | `infrastructure/sqlite_user_repository.rs` | process |
| Repository, hasher and folder adapter | `service/auth_service.rs`, behind `Arc<dyn …>` | process |

Mounted once in `app::state::mount`, inside the Tauri setup hook, because the
application data directory is only resolvable once the handle exists.

## Storage and migrations

`infrastructure/database.rs` opens the database, enables `foreign_keys`, then
applies pending numbered migrations embedded with `include_str!`. The schema
version lives in `PRAGMA user_version`; each migration and its version bump run
in one transaction.

| File | Purpose |
| --- | --- |
| `migrations/0001_create_users.sql` | `users` table: UUID primary key, unique trimmed username, Argon2id hash, `created_at` |
| `migrations/0002_add_user_timezone.sql` | Adds the account's IANA `timezone`, defaulting existing rows to `UTC` (ADR 0025) |

Migrations are append-only: once a version has run on a machine it is never
edited.

## Not implemented

- No sign-out, no password change, no recovery.
- No session token and no "current user" state: `sign_in` only verifies and
  returns the account.
- No event is emitted when an account is created.
- No game data is written into the account folder yet; only the folder exists.
- No tests, no fixtures, no benchmarks.
