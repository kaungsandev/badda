# `_template` — backend feature skeleton

Reference skeleton. **Never shipped, never registered.** Copy this folder when the User assigns a new feature, then rename the folder, the symbols and the README.

```
<feature_name>/
├─ commands/          # Tauri commands: thin adapters. No rules, no SQL, no std::fs
│  └─ mod.rs
├─ dto/               # Serde wire types — SOURCE OF TRUTH for the IPC contract (ADR 0003)
│  └─ mod.rs
├─ service/           # Use cases, transactions, orchestration
│  └─ mod.rs
├─ domain/            # Entities, value objects, invariants, repository + port TRAITS
│  └─ mod.rs
├─ infrastructure/    # Trait implementations: SQLite, filesystem, platform adapters
│  └─ mod.rs
├─ mod.rs             # Feature façade: register(), state(), event ids
└─ README.md
```

## Dependency direction (enforced)

```
commands → service → domain ← infrastructure
    ↘          ↘         ↗
                 core (shared kernel: error, result, ids, traits, events)
```

- `commands/` may import `service/`, `dto/`, `core`. Nothing imports `commands/`.
- `service/` may import `domain/`, `core`. It orchestrates; it owns no storage details.
- `domain/` may import `core` only. **No `tauri::`, no `serde`-driven logic, no `std::fs`, no SQL, no async runtime, no other feature.**
- `infrastructure/` implements domain traits and may use `rusqlite`, `std::fs`, `platform/`.
- `dto/` maps from `domain/`; domain types never appear in a command's signature.

## Feature façade

`mod.rs` exposes exactly one entry point used by the composition root:

```rust
pub fn register(builder: tauri::Builder<Wry>, state: &AppState) -> tauri::Builder<Wry>
```

It registers the feature's commands and, if the feature owns state, mounts it through a `core` trait. No other `pub` items beyond what `app` needs.

## Checklist when instantiating

1. Folder name in `snake_case`, matching the UI `kebab-case` twin.
2. `README.md` filled: responsibility, commands, events, owned state, persistence tables.
3. `src-tauri/src/features/mod.rs`: module declaration + registration line.
4. `src-tauri/src/app/state/mod.rs`: state mount, only if the feature owns state.
5. Migration added in `src-tauri/migrations/` only if the feature persists data.
6. `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are commit-gated (`AGENTS.md` §7.2) — not written at instantiation time.
