---
name: ipc-contract
description: Define or change one IPC contract between the UI and the Rust core - a Tauri command, an event, or both - keeping the Rust DTO as the single source of truth and the TypeScript mirror field-for-field. Use when adding a command or event, changing a payload, or defining the request/response shape of a feature. Do not use for internal refactors that do not cross the IPC boundary.
---

# IPC contract

One contract change, both sides, in lockstep. See `docs/adr/0003-ipc-contract.md`.

## When to use

- A feature needs a new command or event.
- A payload gains or changes a field.
- An error code must be introduced or split.

## When not to use

- Pure internal logic that never crosses the boundary.
- Removing a field or changing its meaning → needs an ADR first, then this skill.

## Inputs required

| Input | Example |
| --- | --- |
| Feature name | `inventory` |
| User intent | "list items", "equip item" |
| Request fields | `{ slot: ItemSlot }` |
| Response fields | `{ items: ItemDto[] }` |
| Failure cases | `inventory.item_not_found` |
| Push notification? | yes/no |

## Procedure

1. **Choose the kind.** Request/response → command. Stream, broadcast or multi-listener → event. Never both for the same intent.
2. **Name it.**
   - Command: `<feature>.<verb>_<noun>`, lowercase, snake in the noun phrase — `inventory.list_items`.
   - Event: `<feature>:<event>` — `inventory:item_added`.
3. **Write the Rust DTO first** in `src-tauri/src/features/<f>/dto/`:
   - `#[derive(Debug, Clone, Serialize, Deserialize)]`
   - `#[serde(rename_all = "camelCase")]`
   - suffix `Dto`; no domain types as fields; no `Option` used as a "missing" sentinel.
4. **Add the use case** in `service/` — one method per command, typed with domain types, returning `AppResult<…>`.
5. **Add the command** in `commands/` — deserialize, validate shape only, call exactly one service method, map the result to the DTO, map `AppError` to the error payload. No logic, no IO.
6. **Register the command** in the feature's command list so `mod.rs` picks it up.
7. **Add the event id and payload** in `src-tauri/src/core/events.rs`, and emit it from `service/` (never from `commands/` or `domain/`).
8. **Mirror the contract in TypeScript** at `src/features/<f>/api/types.ts` — every field, same optionality, same casing. Exactly one mirror, no third copy anywhere.
9. **Write the client wrapper** in `src/features/<f>/api/client.ts` — build the request, call `invoke`, unwrap the envelope, map DTO → domain type, return a `Result`.
10. **Write the subscription** in `src/features/<f>/api/events.ts` if the contract is an event — return an unsubscribe function, never a bare listener.
11. **Document it** in both feature `README.md` files: command table, event table, error codes.
12. **Report** and stop. The iteration entry is commit-gated (`AGENTS.md` §7.2) and is not written here.

## Envelope (never vary it)

```
request:  { ...fields }
success:  { ok: true, data: T }
failure:  { ok: false, error: { code: string, message: string, detail?: string } }
```

Error codes are stable identifiers (`inventory.item_not_found`), never sentences. The UI branches on `code`, never on `message`.

## Checklist

- [ ] Rust DTO exists and is the only definition of the wire shape
- [ ] TS mirror is field-for-field identical
- [ ] command id matches `<feature>.<verb>_<noun>`
- [ ] event id matches `<feature>:<event>`
- [ ] service holds the logic; command holds none
- [ ] domain types never appear in a command signature
- [ ] envelope respected on both sides
- [ ] error codes enumerated
- [ ] feature READMEs updated
- [ ] no iteration entry written (commit-gated, `AGENTS.md` §7.2)

## Forbidden

- `invoke` outside `api/`.
- Hand-editing a generated type file (there are none; the mirror is hand-written on purpose).
- Changing an existing payload in a way that breaks another feature without an ADR.
- Adding a command that wraps several unrelated intents.
- Running type generation, builds or tests.
