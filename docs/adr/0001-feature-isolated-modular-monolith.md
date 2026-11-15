# ADR 0001 — Feature-isolated modular monolith

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-001
- **Supersedes:** —

## Context

The application is a desktop game developed incrementally, feature by feature, by different AI agents across different models and editors. The dominant failure mode in that setting is **cross-feature coupling**: an agent touching feature A to satisfy feature B, breaking A, and making review impossible.

A classic layered layout (all controllers together, all services together, all repositories together) maximises the chance that two iterations edit the same file. It also makes a feature impossible to delete or reason about in isolation.

## Decision

The codebase is organised as a **modular monolith of feature modules** surrounded by a thin shared kernel and a single composition root.

```
composition root (app/)  →  features/<name>/…  →  shared kernel (core/ lib/)
        ↑                                              ↑
   only registration                     feature-agnostic primitives
```

- Each feature is a folder pair: `src/features/<kebab>/` and `src-tauri/src/features/<snake>/`, with the same base name.
- Each feature is internally layered (§ `docs/PROJECT_STRUCTURE.md`), so it keeps the benefits of layering **inside** the boundary.
- A feature exposes exactly one public surface: `index.ts` (UI) and `mod.rs` (Rust).
- The composition root is the only code that knows all features exist.
- Adding a feature is additive: new folder + registration lines. Removing a feature is subtractive: delete the folder + registration lines.

## Consequences

**Positive**

- Feature iterations touch one folder pair plus at most three registration lines.
- Features can be reviewed, tested, replaced or deleted independently.
- Duplicated-but-local code inside a feature is cheaper than shared code that couples features.

**Negative**

- Some duplication between features is intentional and must be tolerated.
- Shared code must be promoted to `lib/` or `core/` deliberately, via an ADR.
- Agents must be told the boundary explicitly — hence `AGENTS.md` §4.

## Rules enforced

1. No imports between features' internals.
2. `lib/` and `core/` never import features.
3. `app/` is the only registrar.
4. Cross-feature collaboration happens through `core` traits or the event bus, never through direct calls.
5. Only three registration files may be edited outside a feature folder (`AGENTS.md` §4.4).

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Global layered layout (controllers/services/repositories shared by all features) | Every iteration edits the same directories; no isolation |
| Micro-frontend / separate packages per feature with a workspace | Ceremony and build complexity without a functional gain for a single-binary game |
| Single-folder features without internal layers | Cheap at first, but rules and persistence leak into UI code |
