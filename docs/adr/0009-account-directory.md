# ADR 0009 — Account directory: read-only `auth.list_users`

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —
- **Extends:** ADR 0007

## Context

ADR 0007 rule 7 fixes the account contract at two commands: `auth.register_user` creates an account and `auth.sign_in` verifies one. Both require the player to already know their username, and `sign_in` deliberately answers the same `auth.invalid_credentials` for an unknown username and a wrong password, so the UI cannot tell a returning player from a new one.

The User asked the start page to show the accounts that already exist, let the player pick one and type only the password, and create a new account from the same form when the name is not listed. Without a read of the account table, the only way to find out whether a name exists is to attempt registration, which reports a real player's own account as `auth.username_taken`.

The account table is already owned by the `auth` feature (D9, ADR 0007), and a projection of stored state over IPC is the normal shape of this application (D13, ADR 0003).

## Decision

1. **A third command joins the account contract:** `auth.list_users`. ADR 0007 rules 1–6 and 8 stay in force unchanged; only rule 7's "two commands" is widened by this ADR.
2. **It is read-only.** It takes no request payload and writes nothing: no account, no folder, no event.
3. **It returns `Vec<UserDto>` — identity and display name only.** The password hash, the creation timestamp and the game folder path never cross the boundary (ADR 0007 rule 5).
4. **The order is fixed by the database:** username ascending (`ORDER BY username ASC` in `infrastructure/sqlite_user_repository.rs`). The service and the command do not sort, slice or paginate.
5. **No new error code is introduced.** An unreadable table surfaces as `core.storage_unavailable`, like every other storage failure.
6. **The list is a projection, not a session.** The UI rebuilds it on every mount; holding it implies nothing about who is signed in (ADR 0004).
7. **No further account command is added in this iteration.** Sign-out, deletion, rename and password change remain unassigned.

## Consequences

**Positive**
- The start page distinguishes a returning account from a new name without guessing and without treating the player's own account as an error.
- The wire shape is the existing `UserDto`, so no second DTO and no second TS mirror appear.
- Ordering lives in one place, so two consumers cannot disagree about it.

**Negative**
- One more command on the account surface, and the ADR 0007 sentence "two commands carry the contract" is now historically inaccurate on its own.
- The list is unbounded: every account on the machine is read on every mount. Acceptable while accounts are created by hand on one machine.
- Listing usernames makes the set of local accounts observable to the UI; a future multi-user machine may want to revisit that.

## Rules enforced

1. `AuthPort` exposes `list_users`; the command calls it and maps to `UserDto` — no SQL in `commands/`.
2. `auth.list_users` takes no request argument and returns `{ ok: true, data: UserDto[] }`.
3. `UserDto` carries `id` and `username` only; no hash, no timestamp, no path.
4. The repository is the only place that orders the result; the query contains `ORDER BY username ASC`.
5. No new `AppError` variant and no new error code accompanies the command.
6. The UI holds the list in local screen state only; no Zustand slice and no persisted copy is created for it.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Try `auth.register_user` and fall back to `auth.sign_in` | An existing name returns `auth.username_taken`, so a returning player is shown an error before they can sign in. |
| Try `auth.sign_in` and fall back to `auth.register_user` | A mistyped password on an existing name would surface as `auth.username_taken`, which describes the wrong problem. |
| A "does this username exist" probe | One command per keystroke for information the page needs once, and it still leaks existence one name at a time. |
| Emit an event when the account table changes | The list is read once per mount; an event adds a subscription, an unlisten path and a stale-state class of bug for no gain. |
| Cache the directory in a store | A second copy of stored state that has to be invalidated after every registration. |
| Return hashes or folder paths with the list | Credential material and filesystem layout would cross IPC, breaking ADR 0007 rules 4 and 5. |
