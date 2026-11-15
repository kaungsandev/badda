# ADR 0010 — User account deletion

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —
- **Extends:** ADR 0007, ADR 0009

## Context

ADR 0007 gives every local account a database row and a game-data folder named
by its UUID. The account directory displays those accounts on the start page,
but there is no operation to remove one. Deleting these two resources uses
different storage mechanisms and cannot be made atomic. The behavior on partial
failure must be explicit, and the player must confirm this destructive action.

## Decision

1. Add the request/response command `auth.delete_user`. Its request carries
   `userId`; its success data carries the deleted `userId` only.
2. Require an explicit confirmation in the account directory before invoking
   the deletion command.
3. Attempt to remove both the account row and its UUID-named game folder,
   regardless of whether the other removal succeeds. Do not restore either
   resource or offer an undo operation.
4. Return `auth.user_deletion_failed` if either removal fails. Log each failed
   removal and do not include a filesystem path in the response.
5. On command success, remove the account from the mounted account directory.
6. Preserve ADR 0007's identity, password, storage-location and IPC-boundary
   rules.

## Consequences

**Positive**
- The player can remove an account and its game data from the start page.
- A failure in one storage operation does not prevent attempting the other.

**Negative**
- The account row and folder cannot be removed atomically; a failed operation
  can leave one resource behind.
- Deletion is permanent, and the command provides no recovery or undo.

## Rules enforced

1. The TypeScript client invokes `auth.delete_user` with `{ request: { userId } }`.
2. The success DTO contains only `userId`; no filesystem path crosses IPC.
3. The service attempts both row removal and folder removal before returning.
4. The command reports `auth.user_deletion_failed` if either removal fails.
5. The account-directory UI invokes deletion only after explicit confirmation.
6. A successful response removes the deleted account from the mounted directory.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Stop after the first failed removal | The user requested an attempt to delete both resources even when one fails. |
| Restore the successful deletion when the other fails | The user specified that deletion has no recoverable action. |
| Delete immediately when the row action is clicked | Permanent account and game-data deletion requires confirmation. |
