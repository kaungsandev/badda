# ADR 0007 — Local player accounts

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

`docs/PROJECT_SPECIFICATION.md` §1.2 originally listed accounts as out of scope for v1. The User assigned a start page that collects a username and a password, and then asked the backend to persist that player as a real user, give it a stable identity and a folder of its own for game data.

Without a decision three things stay undefined: what identifies a player (a username is human-chosen and can be repeated), how the password is stored (a typed password must never be written as-is), and where a player's game data lives (one shared directory makes two players overwrite each other).

SQLite is already locked (D9) and the application data directory is the only allowed location for player data (§7).

## Decision

1. **Accounts are in scope.** The application owns local player accounts. There is no network, no server and no cloud sync.
2. **Identity is a UUID v4**, generated when the account is created and never reused. The primary key of the account row is this identifier.
3. **The username is unique and trimmed.** Two accounts may not share a username. Uniqueness is exact and case-sensitive (the SQLite `UNIQUE` constraint is the authority). The username is a display label, not an identifier.
4. **The password is stored only as an Argon2id PHC string** produced by the `argon2` crate with a random per-password salt. The plain password never reaches the database, a log line or an error message.
5. **The password rule is at least 8 characters**, counted in UTF-16 code units so the Rust side and the start page apply the same rule. The username rule is non-empty after trimming.
6. **Each account owns one game folder** at `<app-data>/users/<uuid>/`. The username never appears in a path. The folder is created when the account is created and is the only place that account's game data is written.
7. **Two commands carry the contract**: `auth.register_user` creates an account, and `auth.sign_in` verifies an existing one. Both return the account's `id` and `username`; the folder path never crosses the IPC boundary (§7).
8. **The database file is `<app-data>/badda.sqlite3`**, opened once at boot from `infrastructure/` and migrated through the numbered files in `src-tauri/migrations/` (D10).

## Consequences

**Positive**
- A player keeps one identity across sessions and one folder per identity, so save data cannot collide.
- Passwords are not recoverable from the database.
- No account data leaves the machine; the app still works offline.
- The folder name is path-safe on every OS, independent of what the player typed.

**Negative**
- Argon2id adds a new crate and makes the first account creation measurably slower by design.
- Usernames are case-sensitive, so `Alice` and `alice` are two different accounts.
- Deleting an account is not implemented; the row and the folder are permanent for now.
- There is no password recovery: a forgotten password means a new account.
- The account row and the game folder are two resources without a shared transaction; creation compensates on failure and can still leave a folder behind after a crash.

## Rules enforced

1. `users.username` carries a `UNIQUE` constraint; no Rust code enforces uniqueness by reading first.
2. `users.password_hash` stores an Argon2id PHC string; the request DTO's `password` field is never written to the database.
3. Every `id` value in `users` is a UUID v4 string produced by `core::ids::UserId::generate`.
4. The folder path is built as `<app-data>/users/<uuid>` inside `infrastructure/`; no username, no other segment.
5. No command returns a filesystem path; `UserDto` carries `id` and `username` only.
6. `domain/` contains no `rusqlite`, `argon2`, `std::fs` or `tauri` usage.
7. Migrations are numbered files in `src-tauri/migrations/` and are never edited after they run.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Anonymous per-launch identity | Game data would be unreachable after restart; the User asked for a stored user. |
| Username as the primary key | The User wants a dedicated identity, and a username is a display label that may need to change. |
| Plain-text or reversibly encrypted password | The password becomes readable from the database file. |
| bcrypt | Not chosen by the User; Argon2id is the current recommendation. |
| SHA-256 with a salt | Fast by design, therefore weak against offline guessing. |
| `<app-data>/users/<username>/` | Requires sanitising the username for every OS and collides when two accounts share a name. |
| One shared game-data directory | Two players overwrite each other's files. |
