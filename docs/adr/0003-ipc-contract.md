# ADR 0003 — IPC contract: commands, events, DTO mirroring, error envelope

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-001
- **Supersedes:** —

## Context

The UI and the Rust core are separate programs sharing a serialisation boundary. Without a fixed contract, each feature invents its own naming, payload shape and error handling, and the boundary degrades into an untyped RPC soup that no agent can reason about statically.

## Decision

### Naming

| Kind | Pattern | Example |
| --- | --- | --- |
| Command | `<feature>.<verb>_<noun>` | `inventory.list_items` |
| Event | `<feature>:<event>` | `inventory:item_added` |
| Rust DTO | `XxxDto` with `#[serde(rename_all = "camelCase")]` | `ItemDto` |
| TS mirror | `XxxDto` in `features/<f>/api/types.ts` | `ItemDto` |

### Shape

- Every command takes **one** object argument and returns an envelope:
  `{ ok: true, data: T } | { ok: false, error: { code, message, detail? } }`.
- `code` is a stable, enumerated string (`"inventory.item_not_found"`), never a message.
- Commands are request/response only. Streams, subscriptions and multi-listener notifications are events.
- Every event has a typed payload declared in `core::events` and mirrored in `src/lib/events`.

### Ownership of truth

- Rust `dto/` is the **source of truth** for every wire type.
- The TypeScript mirror is a field-for-field copy. Exactly one mirror, in `api/types.ts`.
- The mirror is never generated at build time in v1; it is hand-maintained and diffable. Divergence is a review defect.
- Field additions are backward compatible. Field removals, renames or semantic changes require a new ADR.

### Boundaries

- Only `features/<f>/api/` may call `invoke` or subscribe to events.
- Only `commands/` may expose a Tauri command.
- Only `commands/` maps domain errors to the error DTO.
- Domain types never cross the wire. Domain structs are never `serde`-annotated for IPC.

## Consequences

**Positive**

- The boundary is statically greppable and reviewable without running anything.
- Stable error codes let the UI branch without parsing messages.
- Hand-mirrored types keep the contract explicit and prevent accidental leaking of internal fields.

**Negative**

- The mirror can drift; only human review catches it (this is an accepted, human-owned risk).
- Two files must be edited for each contract change.

## Rules enforced

1. `invoke` outside `api/` is a defect.
2. Domain types as command return values is a defect.
3. Untyped events or missing event payload declarations are defects.
4. Error messages are never used for control flow in the UI; `code` is.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Auto-generated TS types from Rust (`ts-rs`, `specta`) | Adds a codegen step and a build-order dependency; the mirror is small and explicit |
| Raw `Result<T, String>` from commands | Loses structure, forces string matching |
| REST/HTTP bridge between UI and core | Unnecessary local network surface |
