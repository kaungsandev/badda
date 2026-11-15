# Template — feature brief

Filled by the User (or by the agent on the User's instruction) **before** implementation starts.
One brief per feature. Stored with the iteration that introduces it and referenced from `docs/ITERATIONS.md` at commit time (`AGENTS.md` §7.2).

---

## Feature

- **Name (folder base):** `<kebab-case>` / `<snake_case>`
- **Iteration:** `IT-___`
- **Owner of verification:** the User

## Purpose

<One paragraph. What the player can do that they could not do before.>

## In scope

- <bullet>

## Out of scope

- <bullet>

## UI surface

| Screen / component | Route | Notes |
| --- | --- | --- |
|  |  |  |

## Commands (IPC)

| Id | Request DTO | Response DTO | Errors |
| --- | --- | --- | --- |
| `<feature>.<verb>_<noun>` |  |  |  |

## Events (IPC, push)

| Id | Payload | Emitted when |
| --- | --- | --- |
| `<feature>:<event>` |  |  |

## State owned

| Side | Location | Shape |
| --- | --- | --- |
| UI | `features/<f>/model/` |  |
| Rust | `features/<f>/…` |  |

## Persistence

- Tables / files touched: <none | list>
- Migration required: <yes/no>

## Dependencies on other features

<Only through `core` traits or events. List the port used.>

## Public surface (the feature's facade)

```ts
// src/features/<f>/index.ts
```

```rust
// src-tauri/src/features/<f>/mod.rs
```

## Acceptance (verified by the User)

- <criterion>

## Explicitly not part of this iteration

- <bullet>
