# `_template` — frontend feature skeleton

Reference skeleton. **Never shipped, never imported.** Copy this folder when the User assigns a new feature, then rename the folder, the symbols and the README.

```
<feature-name>/
├─ api/            # Gateway: the ONLY place that calls invoke / subscribes to events
│  ├─ types.ts     # Mirror of the Rust DTOs, field-for-field (see ADR 0003)
│  ├─ client.ts    # Typed command wrappers + mappers DTO → domain
│  └─ events.ts    # Event subscriptions with unsubscribe lifecycle
├─ components/     # Presentation only: props in, JSX out. shadcn/ui primitives live in src/components/ui
│  └─ <Feature>Screen.tsx
├─ hooks/          # Application services: orchestration, effects, derived state
│  └─ use<Feature>.ts
├─ lib/            # Private pure helpers of this feature
├─ model/          # Types, value objects, Zustand slice (one slice per feature, ADR 0004)
│  ├─ types.ts
│  └─ store.ts
├─ __tests__/      # Populated ONLY when the User asks for tests. Never executed by an agent.
├─ index.ts        # PUBLIC SURFACE (facade). Create it with the first real file set.
└─ README.md       # Responsibility, public surface, commands, events, owned state
```

## Dependency direction

```
components → hooks → api → model
     ↘         ↘      ↘
            lib (shared)  ← src/lib/** and src/components/ui only
```

- `components/` must not import `api/` and must not call `invoke`.
- `hooks/` must not contain JSX.
- `api/` must not contain business rules.
- `model/` must not import React or transport code.
- Nothing in this folder may import another feature's internals. Only `src/features/<other>/index.ts` is legal.

## Public surface

Only `index.ts` is public. No wildcard re-exports. No default exports. Export the screen (if any), the hook that `app/router` needs, and the types other code legitimately needs — nothing else.

## Checklist when instantiating

1. Folder name in `kebab-case`, matching the Rust `snake_case` twin.
2. `README.md` filled: responsibility, commands, events, owned state, public exports.
3. Registration line added in `src/app/router/index.ts`.
4. No cross-feature import introduced.
5. `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are commit-gated (`AGENTS.md` §7.2) — not written at instantiation time.
