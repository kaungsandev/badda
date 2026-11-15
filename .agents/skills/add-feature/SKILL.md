---
name: add-feature
description: Scaffold a new game feature as an isolated folder pair (src/features/<name>/ plus src-tauri/src/features/<name>/) from the _template skeletons, with mandatory layers, a minimal public surface, the three registration lines and the README pair. Use when the User assigns a new feature or asks to create, scaffold, instantiate or copy a feature folder. Do not use to modify an existing feature, and do not use it to write the iteration log or the structure tree - those are commit-gated.
---

# Add a feature

Instantiates one feature. This skill creates structure and wiring only, inside the assigned scope; it does not invent gameplay, does not add dependencies and never runs anything.

Authoritative context, read before starting:

- `AGENTS.md` §4 (isolation), §6 (naming), §10 (report).
- `docs/PROJECT_STRUCTURE.md` §2–§7.

## When to use

- The User assigns a **new** feature with a name and a scope.
- The User asks to "add", "create", "scaffold" or "instantiate" a feature folder.

## When not to use

- Changing an existing feature → that is a normal scoped task, not this skill.
- Renaming, splitting or merging features → requires an ADR first.
- Adding a dependency, crate, plugin or capability → ask the User first.

## Inputs required

| Input | Required | Source |
| --- | --- | --- |
| Feature name in kebab-case | yes | User brief |
| Scope (what the feature does) | yes | User brief |
| Commands / events / state the feature owns | yes | User brief or `docs/templates/feature-brief.md` |
| Persistence needed | yes | User brief |

If any input is missing, stop and ask. Do not guess a scope.

## Procedure

1. **Derive both folder names.** `src/features/<kebab-case>/` and `src-tauri/src/features/<snake_case>/`. Same base name, different casing. Never invent a different base name.
2. **Copy the skeletons.** `src/features/_template/` → target UI folder; `src-tauri/src/features/_template/` → target Rust folder. Copy `README.md` too; never copy `.gitkeep` into a layer that will contain files.
3. **Rename identifiers.** Feature module name in Rust (`mod <snake_case>;`), component names `PascalCase`, hook `use<Feature>`, store slice `<feature>Slice`.
4. **Fill the UI `README.md`.** Responsibility, public exports, commands used, events consumed, owned state.
5. **Fill the Rust `README.md`.** Responsibility, commands exposed, events emitted, owned state, persistence tables.
6. **Implement only the assigned scope**, by layer, in this order:
   1. `domain/` — entities, value objects, invariants, repository trait.
   2. `infrastructure/` — trait implementation (only if persistence or IO is in scope).
   3. `service/` — one method per user intent.
   4. `dto/` — wire types with `#[serde(rename_all = "camelCase")]`.
   5. `commands/` — thin handler per command, registered in the feature's command list.
   6. `api/` (UI) — typed client wrappers + DTO mirror in `types.ts`.
   7. `model/` (UI) — types + one store slice.
   8. `hooks/` (UI) — orchestration.
   9. `components/` (UI) — presentation.
   10. `index.ts` — the public surface.
7. **Register the feature.** Exactly these lines, nothing else outside the feature folder:
   - `src-tauri/src/features/mod.rs`: module declaration + `register(...)` call.
   - `src-tauri/src/app/state/mod.rs`: state mount, only if the feature owns state.
   - `src/app/router/index.ts`: route/screen entry, only if the feature has a screen.
8. **Add a migration** in `src-tauri/migrations/` only if step 6.2 stored data. Never edit an existing migration.
9. **Report** using `AGENTS.md` §10 and stop.

## Commit gating

`docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are **not** written here. They are commit-gated (`AGENTS.md` §7.2) and belong to the `log-iteration` skill, on a task where the User asks to commit. The new folders stay absent from the structure tree until that commit task, and that is expected.

## File checklist

UI side:

- [ ] `api/types.ts`, `api/client.ts` (only if it talks to Rust)
- [ ] `model/types.ts`, `model/store.ts` (only if it owns state)
- [ ] `hooks/use<Feature>.ts`
- [ ] `components/<Feature>Screen.tsx` (only if it has a screen)
- [ ] `index.ts` with curated exports
- [ ] `README.md`
- [ ] no `__tests__/` unless tests were requested

Rust side:

- [ ] `mod.rs` exposing `register(...)`
- [ ] `commands/mod.rs`
- [ ] `dto/mod.rs`
- [ ] `service/mod.rs`
- [ ] `domain/mod.rs`
- [ ] `infrastructure/mod.rs` (only if IO exists)
- [ ] `README.md`

## Forbidden

- Creating a second copy of a shared helper instead of using `src/lib/` or `src-tauri/src/core/`.
- Importing another feature's internals.
- Touching files outside the feature folder and the three registration files.
- Adding `package.json`, `Cargo.toml` entries, capabilities or dependencies.
- Writing tests, running anything, or claiming the feature works.

## Done when

Every checklist item exists, the three registration lines are present, and the report is written. Nothing is executed. The iteration entry and the structure tree are **not** written here — they are commit-gated (`AGENTS.md` §7.2).
