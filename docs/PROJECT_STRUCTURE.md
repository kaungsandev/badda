# PROJECT STRUCTURE — `badda`

Normative document. Describes where every artifact lives and which dependency directions are legal.
Companion documents: `AGENTS.md` (agent rules), `docs/PROJECT_SPECIFICATION.md` (product + locked decisions).

- Version: `1.0` — Iteration 1
- Status: structure and current implementation map.
- Change policy: structural changes require an ADR in `docs/adr/` and the User's approval.

---

## 1. Top-level map

```
badda/
├─ AGENTS.md                     # binding rules for every AI agent
├─ README.md                     # project entry point, pointers only
├─ CLAUDE.md                     # pointer to AGENTS.md (Claude-compatible clients)
├─ app-icon.png                  # application icon source
├─ .mcp.json                     # CANONICAL MCP server set (portable mcpServers format)
├─ opencode.json                 # OpenCode: mcp.servers mirror
├─ .editorconfig                 # editor-neutral formatting baseline
├─ .gitignore                    # Rust + Node + Tauri ignore set
├─ .agents/
│  └─ skills/                    # CANONICAL agent skills (Agent Skills standard)
│     └─ <skill-id>/SKILL.md
├─ .claude/
│  └─ skills/                    # adapters: pointer to .agents/skills (Claude Code)
├─ .codex/
│  └─ config.toml                # Codex CLI: [mcp_servers.*] mirror
├─ .cursor/
│  ├─ mcp.json                   # Cursor: mcpServers mirror
│  └─ rules/                     # Cursor rules (pointers to AGENTS.md + docs)
├─ .gemini/
│  └─ settings.json              # Gemini CLI: mcpServers mirror
├─ .github/
│  ├─ copilot-instructions.md    # pointer to AGENTS.md (GitHub Copilot)
│  └─ skills/                    # adapters: pointer to .agents/skills (Copilot)
├─ .zed/
│  └─ settings.json              # Zed: context_servers mirror
├─ package.json                  # React application manifest
├─ pnpm-lock.yaml                # pnpm dependency lock
├─ pnpm-workspace.yaml           # pnpm workspace declaration
├─ components.json               # shadcn/ui configuration
├─ vite.config.ts                # Vite configuration
├─ tsconfig*.json                # TypeScript project configuration
├─ index.html                    # WebView document
├─ docs/
│  ├─ PROJECT_SPECIFICATION.md   # product, scope, locked stack, iteration roadmap
│  ├─ PROJECT_STRUCTURE.md       # this file
│  ├─ AGENT_TOOLING.md           # MCP + skills inventory, per-client map, limits
│  ├─ THEME.md                   # five color families, tokens, usage rules
│  ├─ ITERATIONS.md              # append-only iteration log
│  ├─ adr/                       # architecture decision records
│  └─ templates/                 # briefs for features, tasks, ADRs
├─ public/                       # static assets served as-is by the web shell
├─ src/                          # React + TypeScript UI (shadcn/ui + Tailwind CSS)
└─ src-tauri/                    # Rust core (Tauri v2 host process)
   ├─ Cargo.toml, Cargo.lock     # Rust package manifest and dependency lock
   ├─ build.rs                   # Tauri build integration
   ├─ tauri.conf.json            # Tauri application configuration
   ├─ capabilities/               # Tauri permissions
   ├─ icons/                     # application icons
   ├─ migrations/                # append-only SQLite migrations
   └─ src/                       # Rust application source
```

Two build sides, strictly separated by the IPC boundary. The UI never touches the file system, the database, or the OS directly; the Rust core never renders or knows about components.

---

## 2. Frontend — `src/`

```
src/
├─ main.tsx                      # React entry
├─ app/                          # COMPOSITION ROOT (only place that knows all features)
│  ├─ App.tsx                    # route, user and notification composition
│  ├─ providers/                 # reserved shared provider mount point
│  ├─ router/index.ts            # screen registry
│  └─ shell/AppShell.tsx         # global sidebar and layout chrome
├─ components/
│  └─ ui/                        # generic Avatar, Button, Card, Input, Label primitives
├─ features/                     # ONE FOLDER PER GAME FEATURE
│  ├─ _template/                 # copy-me reference skeleton, never shipped
│  │  ├─ api/.gitkeep
│  │  ├─ components/.gitkeep
│  │  ├─ hooks/.gitkeep
│  │  ├─ lib/.gitkeep
│  │  ├─ model/.gitkeep
│  │  ├─ __tests__/.gitkeep
│  │  └─ README.md
│  ├─ auth/                      # local account start page
│  │  ├─ api/                    # auth command ids, DTO mirror and client
│  │  ├─ components/             # AuthScreen, password control and deletion dialog
│  │  ├─ hooks/                  # credentials, directory and auth orchestration
│  │  ├─ lib/                    # Ding action notification wrapper
│  │  ├─ model/                  # credential types, validation and failure mapping
│  │  ├─ __tests__/.gitkeep      # test placeholder
│  │  ├─ index.ts                # AuthScreen public surface
│  │  └─ README.md
│  └─ home/                      # Home screen placeholder and public surface
│     ├─ api/.gitkeep
│     ├─ components/HomeScreen.tsx
│     ├─ hooks/.gitkeep
│     ├─ lib/.gitkeep
│     ├─ model/.gitkeep
│     ├─ __tests__/.gitkeep
│     ├─ index.ts
│     └─ README.md
├─ lib/                          # SHARED KERNEL (UI side) — feature-agnostic, no feature imports
│  ├─ ipc/                       # typed invoke client
│  ├─ events/.gitkeep
│  ├─ result/.gitkeep
│  └─ utils/                     # shared UI utilities
├─ assets/.gitkeep
├─ styles/                       # globals.css, palette.css and theme.css
└─ types/                        # IPC, navigation and signed-in user types
```

### 2.1 Frontend layer rules

| Layer | Owns | Must not contain |
| --- | --- | --- |
| `app/` | wiring, routing, providers, global shell | feature logic, business rules |
| `components/ui/` | dumb, reusable primitives | feature knowledge, I/O |
| `features/<f>/components` | rendering of that feature | `invoke`, store writes, cross-feature imports |
| `features/<f>/hooks` | orchestration, effects, derived state | JSX, direct transport calls (delegates to `api/`) |
| `features/<f>/api` | transport, DTO mapping, subscription lifecycle | JSX, business rules |
| `features/<f>/model` | types, invariants, state slice | React, transport |
| `features/<f>/lib` | private pure helpers | anything shared with other features |
| `features/<f>/index.ts` | curated exports | wildcard re-exports of internals |
| `lib/` | cross-feature primitives | imports of `features/**` |

**Dependency direction:** `app → features → lib → components/ui`. Never upward, never sideways between features.

---

## 3. Backend — `src-tauri/src/`

```
src-tauri/
├─ capabilities/                 # Tauri v2 permission manifests (one JSON per window/scope)
├─ icons/                        # application icons per platform
├─ migrations/                   # SQL migrations, one file per version, append-only
├─ tests/.gitkeep
└─ src/
   ├─ main.rs                    # process entry: delegates to lib::run()
   ├─ lib.rs                     # crate root: declares modules, calls app::build()
   ├─ app/                       # COMPOSITION ROOT (only place that knows all features)
   │  ├─ ipc/mod.rs              # invoke-handler aggregation
   │  ├─ state/mod.rs            # mounts auth state behind AuthPort
   │  └─ window/mod.rs           # window creation and platform configuration
   ├─ core/                      # SHARED KERNEL (Rust side) — no feature imports
   │  ├─ error.rs                # AppError taxonomy + IPC serialisation
   │  ├─ result.rs               # AppResult<T> alias, error conversion helpers
   │  ├─ ids.rs                  # typed ids (newtypes), no naked String ids
   │  ├─ traits.rs               # cross-feature ports (Clock, Storage, EventSink, ...)
   │  ├─ events.rs               # event ids + payload envelopes (observer infrastructure)
   │  ├─ config.rs               # app-level configuration loading contract
   │  └─ logging.rs              # tracing setup contract
   ├─ features/                  # ONE FOLDER PER GAME FEATURE
   │  ├─ mod.rs                  # registry for auth and home
   │  ├─ _template/              # backend feature skeleton
   │  │  ├─ commands/.gitkeep
   │  │  ├─ domain/.gitkeep
   │  │  ├─ dto/.gitkeep
   │  │  ├─ infrastructure/.gitkeep
   │  │  ├─ service/.gitkeep
   │  │  └─ README.md
   │  ├─ auth/                   # local account lifecycle
   │  │  ├─ commands/            # list, register, sign-in and delete commands
   │  │  ├─ dto/                 # credential, account and deletion wire DTOs
   │  │  ├─ service/             # account use cases and deletion orchestration
   │  │  ├─ domain/              # account model, validation and repository ports
   │  │  ├─ infrastructure/      # SQLite, Argon2id and per-user folder adapters
   │  │  ├─ mod.rs                # feature façade and AuthPort implementation
   │  │  └─ README.md
   │  └─ home/                   # reserved feature skeleton
   │     ├─ commands/.gitkeep
   │     ├─ domain/.gitkeep
   │     ├─ dto/.gitkeep
   │     ├─ infrastructure/.gitkeep
   │     ├─ service/.gitkeep
   │     └─ README.md
   └─ platform/                  # OS adapters behind core traits
      ├─ windows/
      ├─ linux/
      └─ macos/
```

### 3.1 Backend layer rules

| Layer | Owns | Must not contain |
| --- | --- | --- |
| `app/` | wiring, state mounting, handler aggregation | feature rules, SQL, business logic |
| `core/` | shared error/result/ids/traits/events | feature specifics |
| `commands/` | deserialise → validate shape → call **one** service method → map to DTO | business rules, SQL, `std::fs`, `unwrap` |
| `dto/` | wire contract, serde attributes, mapping functions | domain behaviour |
| `service/` | use cases, transactions, orchestration, permission checks | `tauri::`, rendering concerns |
| `domain/` | entities, value objects, invariants, repository & port traits, pure functions | `tauri::`, `serde`-driven logic, `std::fs`, SQL, async runtime, other features |
| `infrastructure/` | trait impls: SQLite, filesystem, HTTP, platform calls | business rules that belong to domain |
| `platform/` | OS-specific adapters | feature logic |

**Dependency direction inside a feature:** `commands → service → domain ← infrastructure`. `dto` is imported by `commands` and may map from `domain`. Nothing imports `commands`.

---

## 4. Legal dependency matrix

| From ↓ / To → | `app` | own feature | other feature | `core` / `lib` | `components/ui` | `platform` | `infrastructure` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `app` (both sides) | — | ✅ via public surface | ✅ via public surface | ✅ | ✅ | ✅ | ❌ |
| own `commands` | ❌ | ✅ | ❌ | ✅ | — | ❌ | ❌ |
| own `service` | ❌ | ✅ | ❌ (trait only) | ✅ | — | ❌ | ❌ |
| own `domain` | ❌ | ✅ | ❌ (via `core` trait) | ✅ | — | ❌ | ❌ |
| own `infrastructure` | ❌ | ✅ | ❌ | ✅ | — | ✅ | ✅ |
| own `components` | ❌ | ✅ (`hooks`, `lib`, `model`) | ❌ | ✅ | ✅ | — | — |
| own `api` | ❌ | ✅ | ❌ | ✅ | — | — | — |
| `lib/` | ❌ | ❌ | ❌ | ✅ | ✅ | — | — |
| `components/ui` | ❌ | ❌ | ❌ | ✅ | ✅ | — | — |

---

## 5. The feature contract (identical on both sides)

Every feature folder is a **self-contained module** with a fixed shape. Adding a feature must be additive only.

### 5.1 Frontend contract

```ts
// src/features/<name>/index.ts — the ONLY public surface
export { FeatureScreen } from './components/FeatureScreen'; // screen, when the feature has one
export { useFeature } from './hooks/useFeature';             // only what app/ or other features need
export type { FeatureState, FeatureItem } from './model/types';
```

Rules: no wildcard re-exports of internals, no exporting `api/` internals, no default exports.

### 5.2 Backend contract

```rust
// src-tauri/src/features/<name>/mod.rs
pub fn register(builder: tauri::Builder<Wry>, state: &AppState) -> tauri::Builder<Wry>;
// exposes: commands (thin), state handle (behind core traits), event ids (in core::events)
```

Rules: `register()` is the only entry point `features/mod.rs` calls; the module exposes no other `pub` items beyond its DTOs where required; state is handed over as a trait object.

### 5.3 State ownership

- One store slice per frontend feature, owned by the feature, exposed through its hook only.
- One backend state struct per feature, mounted in `app::state` behind a trait from `core`.
- No feature mutates another feature's state. Coordination = event bus or a service owned by `app`.

### 5.4 Runtime flows (structure level)

```
Boot:      main.rs → lib::run → app::build → app::state::mount(features) → features::register(all)
           → app::window::create → UI loads → app/providers → app/router → feature screen

Invoke:    component/hook → feature api/ → lib/ipc invoke("<feature>.<verb>_<noun>")
           → commands/ → service/ → domain/ ← infrastructure/ → DTO → Result payload → api/ maps → model

Event:     domain/service emits → core::events (typed id + payload) → Tauri event
           → lib/events bus → feature api/ subscription → hook → model update → render

Save/Load: (future) memento snapshots via service → infrastructure repository → migrations
```

---

## 6. Where does my code go? (decision table)

| Artifact | Location |
| --- | --- |
| Reusable button/dialog primitive | `src/components/ui/` |
| Screen of a feature | `src/features/<f>/components/<F>Screen.tsx` |
| Transport call to Rust | `src/features/<f>/api/` |
| Type shared by UI only | `src/features/<f>/model/types.ts` |
| Type crossing IPC | Rust `src-tauri/src/features/<f>/dto/` + mirror in `src/features/<f>/api/types.ts` |
| Business rule | Rust `src-tauri/src/features/<f>/domain/` |
| SQL / file access | `src-tauri/src/features/<f>/infrastructure/` |
| OS-specific call | `src-tauri/src/platform/<os>/` behind a `core` trait |
| Cross-cutting error type | `src-tauri/src/core/error.rs`, mirrored by `src/lib/result/` |
| Global window chrome | `src/app/shell/` |
| Route table | `src/app/router/index.ts` |
| Command registration | `src-tauri/src/features/mod.rs` |

---

## 7. Adding a feature (the only supported procedure)

1. User assigns the iteration and the feature name (e.g. `inventory`).
2. Agent copies `src/features/_template/` → `src/features/inventory/` and `src-tauri/src/features/_template/` → `src-tauri/src/features/inventory/`.
3. Agent renames module identifiers, fills the two `README.md` files, implements only the assigned scope.
4. Agent registers: `src/app/router/index.ts`, `src-tauri/src/features/mod.rs`, and `src-tauri/src/app/state/mod.rs` if the feature owns state.
5. Agent appends the iteration entry to `docs/ITERATIONS.md`.
6. Agent reports per `AGENTS.md` §10 and stops.

Renaming, splitting or merging features is a separate iteration and requires an ADR.

## 8. Removing a feature

`src/features/<f>/`, `src-tauri/src/features/<f>/`, its registration lines, its ADR if any, and its iteration entry remain historically untouched — removal is recorded as a new iteration entry. No other feature may need to change.

---

## 9. Current implementation

- The React app registers `auth` and `home`; Ding's toaster is mounted by
  `src/app/App.tsx`.
- The auth feature creates and verifies local accounts, lists the account
  directory, and permanently deletes a confirmed account and its game folder.
- The Rust auth feature stores account rows in SQLite and stores each account's
  game data under its UUID-named folder.
- The Home screen contains no game content.
- Tests directories remain placeholders until requested by the User.

---

## 10. Structure change log

| Iteration | Change |
| --- | --- |
| 1 | Initial structure created: feature-isolated modular monolith, frontend/backend split, shared kernels, ADRs, templates, agent rules. |
| 2 | Added agent tooling: `.agents/skills/` (canonical), `.claude/skills/` and `.github/skills/` (adapters), `.mcp.json` (canonical) plus per-client MCP mirrors, `docs/AGENT_TOOLING.md`, ADR 0005. |
| 3 | Added `src/styles/palette.css` and `src/styles/theme.css`, `docs/THEME.md`, ADR 0006. |
| 4 | Added the React/Tauri toolchain scaffold, app shell and routes, and local auth feature with SQLite account storage, Argon2id password hashing, per-user game folders, and account-directory commands (ADR 0007, ADR 0009). |
| 5 | Added the custom password visibility control to the auth screen. |
| 6 | Aligned Rust auth command identifiers with the dotted IPC contract. |
| 7 | Hid the browser-native password reveal control in the auth screen. |
| 8 | Added confirmed account deletion across SQLite and the per-user game folder (ADR 0010). |
| 9 | Added the Lucide icon to the auth Continue action. |
| 10 | Added Ding notifications for auth submission and confirmed deletion, with package metadata and built-in sound configuration (ADR 0011, ADR 0012). |
