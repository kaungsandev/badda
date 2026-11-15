# ADR 0004 — State ownership: one slice per feature on each side

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-001
- **Supersedes:** —

## Context

A game accumulates mutable state: session state, world state, player state, settings, UI state. A single global store on the UI side and a single global `Mutex<GameState>` on the Rust side are the fastest way to make every feature depend on every other feature — the exact opposite of the isolation requirement.

## Decision

**State has exactly one owner per concern, and the owner is a feature.**

### UI side

- One Zustand slice per feature, created inside `features/<f>/model/`.
- The slice is exported only through the feature's hook (`hooks/use<F>.ts`) and its `index.ts` surface.
- No feature reads or writes another feature's slice. Coordination is done by events or by `app/` wiring.
- Server-derived state is not duplicated: if the Rust core is the authority, the UI slice holds a projection plus loading/error state only.

### Rust side

- One state struct per feature (`features/<f>/service` or `features/<f>/state.rs`), mounted in `app::state` as a trait object from `core::traits`.
- Shared access is mediated by traits, not by direct struct imports.
- Persistence state lives in `infrastructure/` behind a repository trait; the feature state never holds a raw database handle.
- Cross-feature reads happen through `core` ports (e.g. `Clock`, `SaveSlotPort`), never through another feature's struct.

### Ownership rule

The authority for any given fact is one place only. If both sides need it, the Rust core is authoritative and the UI mirrors a projection that can be discarded and refetched.

## Consequences

**Positive**

- Deleting a feature removes its state entirely.
- No global store to serialise, migrate or reason about.
- Concurrency is contained inside one feature's service.

**Negative**

- Some derived values are recomputed per feature instead of shared.
- Cross-feature coordination needs explicit events or ports — deliberate friction.

## Rules enforced

1. No global singleton store, no `static mut`, no `lazy_static` mutable state.
2. A feature never imports another feature's state type.
3. Backend authority is always the Rust side; the UI never invents facts that must persist.
4. Secrets and raw handles never enter UI state.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| One global Redux/Zustand store | Every feature becomes coupled to the store shape |
| One `Mutex<GameState>` for the whole backend | Serialises unrelated features and breaks modularity |
| UI as the authority for persisted data | Duplicates rules in two languages |
