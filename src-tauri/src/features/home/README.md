# Feature — `home` (Rust)

## Responsibility

Reserved backend twin of `src/features/home/`. The assigned scope of this
feature is the home screen frame only, so no Rust code exists here yet.

The Rust toolchain now exists (`src-tauri/Cargo.toml`, `lib.rs`,
`features/mod.rs`), so a later task can add `mod.rs` and register the feature
there. This folder carries the layer skeleton only.

## Layer skeleton

| Folder | Contents |
| --- | --- |
| `commands/` | empty (`.gitkeep`) |
| `dto/` | empty (`.gitkeep`) |
| `service/` | empty (`.gitkeep`) |
| `domain/` | empty (`.gitkeep`) |
| `infrastructure/` | empty (`.gitkeep`) |

## Commands and events

| Kind | Id | Status |
| --- | --- | --- |
| command | — | none |
| event | — | none |

## Owned state

None.

## Not implemented

- No home data, no queries, no persistence, no migration.
- No `mod.rs`: the feature façade, the registration line in
  `src-tauri/src/features/mod.rs` and any command are written only when this
  feature gets an assigned backend scope.
