# PROJECT SPECIFICATION — `badda`

Living normative document. Defines what the product is, which technical decisions are locked, and how iterations are recorded.
Companion documents: `AGENTS.md` (agent rules), `docs/PROJECT_STRUCTURE.md` (directory + layer rules), `docs/ITERATIONS.md` (append-only log, commit-gated).

- Version: `1.0` — Iteration 1
- Status: structure and process defined; gameplay scope intentionally undefined.
- Change policy: any change to a "Locked decision" requires an ADR in `docs/adr/` approved by the User.

---

## 1. Product definition

`badda` is a cross-platform **desktop game application** for Windows, Linux and macOS.

| Aspect | Definition |
| --- | --- |
| Form | Native desktop application (one installable per OS), WebView-rendered UI, Rust-hosted core |
| UI | React + TypeScript, shadcn/ui components, Tailwind CSS |
| Core | Rust: game state, rules, persistence, platform integration |
| Delivery model | Developed **feature by feature**; each feature is an isolated folder pair (one on each side) |
| Isolation goal | Adding, changing or removing a feature must not force edits inside other features |
| Quality ownership | 100 % human. Agents author artifacts; they never execute, run, build or test anything |
| Gameplay genre / rules | **Not defined in this document.** Each gameplay feature is specified by the User in its own iteration brief |

### 1.1 In scope (v1 platform scope)

- One application binary per OS, produced from a single codebase.
- Offline-first behaviour: the game must be playable without a network connection.
- Local persistence of player progress on disk, in the OS-appropriate application data directory.
- Local player accounts: a username and a password stored on this device only, plus the account's IANA timezone; every account owns a game-data folder under the application data directory (ADR 0007, ADR 0025).
- Light/dark theming support at the design-token level (`src/styles`).
- Keyboard and pointer input.

### 1.2 Out of scope (v1) — unless a future iteration states otherwise

- Multiplayer, networking, cloud sync.
- Remote authentication, single sign-on, account recovery.
- In-app purchases, ads, analytics, telemetry, crash reporting.
- Mobile targets, web deployment.
- Auto-update infrastructure.
- Localisation beyond the structural placeholder in `src/app/providers`.

---

## 2. Locked technical decisions

| # | Area | Decision | Rationale (one line) |
| --- | --- | --- | --- |
| D1 | Desktop shell | **Tauri v2** | Native WebView + Rust host, small binaries, first-class Windows/Linux/macOS support |
| D2 | UI framework | **React 19 + TypeScript 5** | Required by shadcn/ui, which is React-first |
| D3 | Styling | **Tailwind CSS v4** + **shadcn/ui** | Mandated by the User |
| D4 | Build tool (UI) | **Vite** | Tauri v2 default integration |
| D5 | Component source | shadcn/ui CLI-generated primitives committed into `src/components/ui/` | Components are owned source, not a runtime dependency |
| D6 | Feature state | **Zustand**, one slice per feature, created inside the feature, exposed through its hook | Minimal, slice-friendly, no cross-feature global |
| D7 | Backend language | **Rust** (edition 2021, MSRV pinned in `Cargo.toml` at scaffold time) | Mandated by the User |
| D8 | Async runtime | **Tokio** via Tauri's managed runtime | Same runtime as Tauri, no second executor |
| D9 | Persistence | **SQLite** through `rusqlite` (`bundled` feature), accessed only from `infrastructure/` | Single-file, offline, cross-platform, no server |
| D10 | Migrations | Numbered SQL files in `src-tauri/migrations/`, append-only | Deterministic schema evolution |
| D11 | Errors | `thiserror`-based `AppError` in `core::error`, serialised to a tagged `{ code, message, detail }` DTO at the IPC boundary | Errors are values; one mapping point |
| D12 | Logging | `tracing` + `tracing-subscriber`, initialised once in `core::logging` | Single initialisation, feature-agnostic |
| D13 | IPC style | Tauri commands, one command per user intent, ids `<feature>.<verb>_<noun>` | Explicit contract, greppable |
| D14 | Push updates | Tauri events, ids `<feature>:<event>`, typed payloads declared in `core::events` | Observer decoupling between features |
| D15 | Serialisation | `serde` with `camelCase` on the wire | JS-native field names, one convention |
| D16 | Architecture | Feature-isolated **modular monolith**: composition root + shared kernel + per-feature layered modules | Matches the "one folder per feature" requirement |
| D17 | Package manager (UI) | **pnpm**, lockfile committed | Deterministic, disk-efficient |
| D18 | Repo layout | Single repository, two sides (`src/`, `src-tauri/`), no nested workspaces | Keeps the feature folder pair obvious |
| D19 | Testing tooling | Not scaffolded in Iteration 1. Added only when the User assigns a "write tests" iteration | Quality is human-owned |
| D20 | CI | Not scaffolded in Iteration 1. Added only on assignment | Avoids unrequested scope |
| D21 | Skill format | **Agent Skills** standard: `.agents/skills/<id>/SKILL.md`, canonical; clients get thin adapters | One procedure, one file, every client |
| D22 | MCP configuration | Canonical `.mcp.json` (`mcpServers`), mirrored per client in `.cursor/`, `opencode.json`, `.zed/`, `.codex/`, `.gemini/` | Portable, reviewable, no runtime needed |
| D23 | Enabled MCP servers | **`context7`** and **`filesystem`** only | Documentation + project-scoped file access; nothing execution-capable |
| D24 | Tooling authority | `AGENTS.md` > docs > skill > MCP tool; tooling never grants an execution exception | Keeps P1–P10 absolute |
| D25 | Color system | **Five families only** — `ink` `pine` `blood` `stone` `paper`, 11 shades each (50–950), OKLCH-derived; supplied hexes pinned at ink 900, pine 800, blood 800, stone 300, paper 50 | Verified palette, exact match to the User's colors |
| D26 | Color authority | Literal colors only in `src/styles/palette.css`; components use semantic tokens from `src/styles/theme.css` | One source of truth, provable by grep |
| D27 | Local player accounts | Unique username, UUID v4 identity, Argon2id password hash, one game folder at `<app-data>/users/<uuid>/`, and the account's IANA timezone selected at registration (ADR 0007, amended by ADR 0025) | Player data stays offline and identity-safe, and the bank has one stored day boundary |
| D28 | Icons | **`lucide-react`** supplies application icons, imported by name; inherited colour, decorative icons `aria-hidden`, icon-only controls carry `aria-label` (ADR 0008). Cafe menu option artwork uses the supplied static SVG assets in `public/cafe/icons/` (ADR 0020). | One stroke language for application icons; individual artwork for cafe options |
| D29 | User account deletion | A confirmed account deletion attempts to remove both its database row and game folder; deletion has no undo (ADR 0010) | A failure in either storage operation does not prevent attempting the other |
| D30 | Primary-action notifications | **Ding** (`@yusufceng1z/ding-react`) is the shared source for asynchronous primary-action feedback, with built-in sound enabled (ADR 0011, ADR 0012) | Loading, success and failure share one accessible notification surface; loading toasts are silent |
| D31 | Randomness | **`rand` 0.10**, reached only through the `RandomSource` domain port (ADR 0013) | One dependency at the workspace edge; the rules stay generator-agnostic |
| D32 | Cafe shift timing | In-memory shift simulated lazily on poll; the UI reads `cafe.get_shift`; no background task and no event (ADR 0014) | No runtime timer or push contract for state that is not persisted |
| D33 | Player wallet | One balance per account in `wallet_balances`, written only by the core — credited at cafe shift close, by za dice and blackjack returns and by bank withdrawals, and debited by market purchases, skill learning, za dice stakes, za blackjack bets/doubles/splits and bank deposits/fixed openings — and read by any feature through `core::traits::WalletPort`; the UI supplies the player id and cannot mint or drain money (ADR 0015, amended by ADR 0016, ADR 0022, ADR 0024, ADR 0025 and ADR 0026) | Money has one owner, one storage location and one controlling layer |
| D34 | Wallet spending | `WalletPort::spend` debits with one conditional `UPDATE`, answers `wallet.insufficient_funds` when the balance is short, and is called by the market purchase service, the skills learning service, the za dice service, the za blackjack service and the bank service; a failed grant, progress write or bank write is refunded through `credit` (ADR 0016, superseded by ADR 0022, amended by ADR 0024, ADR 0025 and ADR 0026) | Purchases, course levels, dice stakes, blackjack stakes and bank deposits need a debit without giving the UI a write path |
| D35 | Effect engine | Domain-scoped `EffectDefinition` in `core::effects` — target, flat/percent, signed value, chance, stacking; inert outside its own domain; no evaluator yet (ADR 0017) | One structure serves every future business |
| D36 | Market and inventory | Two feature pairs: `market` sells a static MMK catalogue through `market.purchase` (wallet spend, then inventory grant); `inventory` owns `owned_items` with `remaining_cups`; linked by `core::traits::InventoryPort` (ADR 0018) | Buying and owning evolve separately with one owner per table |
| D37 | Menu vocabulary | The eleven cafe base ids live in `core::menu`; the cafe keeps prices and display data; the market references the same constants (ADR 0019) | One source for ids that two features read |
| D38 | Payout effect | `EffectTarget::PayoutPercent` adds flat percentage points to the cafe's 1% payout rate; it applies before the below-target halving, is unbounded, and is resolved in `core::effects` (ADR 0021) | One target serves every payout skill with linear level scaling |
| D39 | Skills | Backend `skills` owns fifteen course definitions and per-account `skill_progress`; level *L* costs `base cost × L` from the wallet, repeats each level-1 effect *L* times, and takes `(L−100)×10` real minutes from level 101; effects stay data until a separate cafe iteration (ADR 0023, ADR 0022) | Courses are player progress, not inventory, and effect consumption stays isolated |
| D40 | Za dice game | The backend `za` feature owns chance games; its first game `za.play_dice` takes up to three whole-unit stakes on the two-dice total (below/equal/above 7), debits the total stake before rolling, draws the dice only from `RandomSource`, and returns x1.95/x1.95/x5 stake-included, rounded down (ADR 0024) | The roll is random in the dice, not weighted by the stake or the house |
| D41 | Bank | Backend `bank` owns `bank_accounts`, `bank_fixed_deposits` and `bank_loans`; regular saving earns 5 % per local day compounded, fixed deposits snapshot a data-driven plan (20 % per day for 7 days initially), and at most one loan may borrow up to 100× the regular saving at 7 % per day with unpaid charges held as arrears; days are applied lazily through `chrono-tz` using the account timezone, and wallet money moves only through `WalletPort` (ADR 0025) | Saving and debt have their own owner while the wallet keeps one controlling layer for spendable money |
| D42 | Za blackjack | The backend `za` feature hosts a single-player blackjack game; one in-memory round per account uses a fresh shuffled 52-card deck, Hit/Stand/Double/Split, a 3:2 natural, a dealer who stands on all 17 and peeks on an Ace or ten-value up card, wallet debits at deal/double/split and one settlement credit, with the stake forfeited if the process ends mid-hand (ADR 0026) | A multi-step chance game reuses the existing feature, randomness port and wallet owner without new persistence |

---

## 3. Architecture

### 3.1 Shape

```
┌──────────────────────────────────────────────────────────────┐
│  UI (WebView)            React + Tailwind + shadcn/ui        │
│                                                              │
│  app/  ── composition root (router, providers, shell)        │
│  features/<f>/  ── components → hooks → api → model          │
│  lib/  ── shared kernel (ipc, events, result, utils)         │
└───────────────────────────────┬──────────────────────────────┘
                                │  IPC: commands (request/response)
                                │       events  (push)
┌───────────────────────────────┴──────────────────────────────┐
│  CORE (Rust / Tauri)                                         │
│                                                              │
│  app/  ── composition root (state mount, handler aggregation)│
│  features/<f>/  ── commands → service → domain ← infra       │
│  core/  ── error, result, ids, traits, events, config, logs  │
│  platform/{windows,linux,macos}  ── OS adapters              │
└──────────────────────────────────────────────────────────────┘
```

### 3.2 Applied patterns (mandatory where the situation exists)

| Pattern | Location | Purpose |
| --- | --- | --- |
| Modular monolith / feature module | `features/<f>/` on both sides | Replace "layers across the app" with "features across the app" |
| Facade / public barrel | `features/<f>/index.ts`, `features/<f>/mod.rs` | One public surface per feature |
| Layered architecture | `commands → service → domain ← infrastructure` | Testable rules, swappable infrastructure |
| Dependency inversion | domain traits in `features/<f>/domain`, cross-feature ports in `core::traits` | Core does not depend on details |
| Repository | `*Repository` trait in `domain`, SQLite impl in `infrastructure` | Persistence behind an interface |
| Use case / command object | one `service` method per user intent | Commands stay thin |
| DTO + Mapper | `dto/` ↔ `api/types.ts` | Contract isolation, no domain leakage |
| Strategy | interchangeable rules (e.g. difficulty, scoring) behind a trait | Variation without branching sprawl |
| Adapter | `platform/{windows,linux,macos}` | OS quirks isolated |
| Observer / event bus | `core::events` ↔ `src/lib/events` | Decoupled push updates |
| Single-owner state | one Zustand slice per feature, one backend state struct per feature | No hidden shared mutability |
| Factory | client/service construction in one module per feature | No inline construction at call sites |
| Result type | `AppResult<T>`, `Result<T, E>` in `src/lib/result` | Errors as values |
| Registry / composition root | `app/router`, `app/ipc`, `app/state` | Open for extension, closed for modification |
| Memento | save/load snapshots, when the save feature is assigned | Serialisable game-state snapshots |

### 3.3 Dependency rules (summary — full matrix in `docs/PROJECT_STRUCTURE.md` §4)

1. `features` may depend on `lib` / `core`; `lib` / `core` never depend on `features`.
2. No feature imports another feature's internals. Backend cross-feature use goes through a `core` trait.
3. `domain/` is framework-free: no `tauri`, no SQL, no filesystem, no async runtime.
4. Only `api/` calls `invoke`; only `infrastructure/` touches SQL and the filesystem.
5. `app/` is the only place that registers features.

---

## 4. IPC contract specification

- Command id: `<feature>.<verb>_<noun>` — `inventory.list_items`.
- Payload: single object argument, `camelCase`, versioned via field addition only (never field removal without an ADR).
- Response envelope: `{ ok: true, data: T } | { ok: false, error: { code, message, detail? } }`.
- Errors: enumerated `code` strings, stable across versions, mapped from `AppError` in one place.
- DTO source of truth: Rust `dto/`. TypeScript mirror: `features/<f>/api/types.ts`, field-for-field, no third copy.
- Commands are pure request/response. Anything asynchronous, streamed or multi-listener is an **event**, not a command.
- Event id: `<feature>:<event>` — `inventory:item_added`; payload typed in `core::events` and mirrored in `src/lib/events`.

---

## 5. Runtime flow specification

| Flow | Sequence |
| --- | --- |
| Boot | `main.rs` → `lib::run` → `app::build` → `app::state::mount` → `features::register` → `app::window::create` → UI mounts → `app/providers` → `app/router` → feature screen → feature `model` initialised → feature `api` requests |
| Invocation | UI event → `components` → `hooks` → `api` → `lib/ipc` → Rust `commands` → `service` → `domain` (with `infrastructure` behind traits) → DTO → envelope → `api` mapper → `model` update → re-render |
| Push update | `service`/`domain` → `core::events` → Tauri event → `lib/events` → feature `api` subscription → `model` → render |
| Persistence | `service` → `domain` repository trait → `infrastructure` SQLite → `migrations` |
| Shutdown | window close → `app::state` drop → flush pending writes through `service` teardown |

---

## 6. Platform support

| OS | Minimum target | Notes |
| --- | --- | --- |
| Windows | Windows 10 (1809+) | WebView2 required by Tauri |
| macOS | macOS 10.15+ | WKWebView |
| Linux | WebKitGTK-based distributions | WebKitGTK runtime required by Tauri |

OS-specific behaviour must be implemented as an adapter inside `src-tauri/src/platform/<os>/` and reached through a trait declared in `core::traits`. No `#[cfg]` branching inside feature modules.

---

## 7. Security and capabilities

- Tauri v2 capability manifests in `src-tauri/capabilities/`, one file per window/scope; deny-by-default.
- No shell execution, no arbitrary filesystem access, no remote content loading.
- The UI never receives raw filesystem paths it can act on; all IO is mediated by commands.
- Secrets are not stored in the repository. Player data lives in the OS app-data directory.

---

## 8. Iteration record

Iterations are listed only in `docs/ITERATIONS.md`, which is **commit-gated** (`AGENTS.md` §7.2). This document does not repeat that list. The open questions below list only what the User still has to decide.

### 8.1 Open decisions

These are user-owned decisions. They are not proposals; they are required inputs.

Resolved:

| # | Question | Resolution |
| --- | --- | --- |
| Q1 | Which feature is assigned next (name + scope)? | `auth` — a start page that collects a username and a password of at least 8 characters and continues to `home`; `home` — an empty home screen rendered inside the collapsible sidebar shell (`src/app/shell/`); `auth` backend — local accounts persisted in SQLite, UUID identity, Argon2id hash, one game folder per account (ADR 0007) |
| Q3 | Whether the toolchain scaffold is next | The **UI** toolchain is scaffolded (pnpm, Vite, TypeScript, Tailwind v4, shadcn primitives, route registry). The **Rust/Tauri** scaffold is added together with the `auth` backend: `Cargo.toml`, `build.rs`, `tauri.conf.json`, capabilities, `lib.rs`/`main.rs`, `core/` modules, `features/mod.rs`, `app/` composition root |

Still open:

| # | Question | Needed for |
| --- | --- | --- |
| Q2 | Game genre and the first gameplay feature brief | Gameplay features |
| Q4 | Persistence requirement (in-memory vs SQLite) | Repository implementation |
| Q5 | Window model: single main window vs multiple windows | `app/window` |

---

## 9. Human-owned responsibilities (explicit)

The User, and only the User, performs: installation, compilation, running, packaging, releasing, all forms of testing, UI/UX review, flow and state review, pattern conformance review, dependency upgrades, lockfile maintenance and CI execution. Agents author artifacts and stop.

---

## 10. Definition of done for a feature (human-verified)

A feature counts as done when the User confirms all of the following. The agent only guarantees items 1–4 by construction.

1. Folder pair exists (`src/features/<name>/`, `src-tauri/src/features/<name>/`) with the mandatory layer folders.
2. Public surface exists and is minimal (`index.ts`, `mod.rs`).
3. Layer rules from `docs/PROJECT_STRUCTURE.md` §2.1 and §3.1 are respected.
4. Registration lines are present in `app/router`, `features/mod.rs` and (if stateful) `app/state`.
5. Feature README pair documents responsibility, commands, events, owned state.
6. Non-gated `docs/` files updated if contracts changed; the `docs/ITERATIONS.md` entry and the `docs/PROJECT_STRUCTURE.md` tree are written at the next commit task.
7. User has verified build, behaviour, UI, flows and state.

---

## 11. Document change log

| Iteration | Change |
| --- | --- |
| 1 | Created. Locked decisions D1–D20 recorded; architecture, IPC, flows, platform matrix and iteration protocol defined. |
| 2 | D21–D24 added. Agent tooling defined in `docs/AGENT_TOOLING.md` and ADR 0005. |
| 3 | D25–D26 added. Five-family color system, palette and semantic tokens, `docs/THEME.md`, ADR 0006. |
| — | D27 added with ADR 0007: local player accounts (UUID identity, Argon2id, per-user game folder). Accounts move from §1.2 to §1.1. |
| — | Commit-gated records: `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are written only on a commit task (`AGENTS.md` §7.2). |
| — | D28 added with ADR 0008: `lucide-react` as the single icon source. |
| — | D31–D32 added with ADRs 0013 and 0014: `rand` behind the `RandomSource` port, and the cafe shift simulated lazily on poll. |
| — | D33 added with ADR 0015: one wallet per account, credited by the core at shift close, read through the `WalletPort`. |
| — | D34 added with ADR 0016: `WalletPort::spend` for market purchases, with `wallet.insufficient_funds` and a refund path for a failed grant. |
| — | D35 added with ADR 0017: domain-scoped effect definitions in `core::effects` with target, flat/percent, signed value, chance and stacking; no evaluator yet. |
| — | D36 added with ADR 0018: the market sells a static MMK catalogue, the inventory owns purchased items in `owned_items`, linked by `InventoryPort`. |
| — | D37 added with ADR 0019: the cafe drink base ids move to `core::menu` so the market can reference them without importing the cafe. |
| — | D38 added with ADR 0021: `EffectTarget::PayoutPercent` adds flat percentage points to the cafe payout rate, before the below-target halving. |
| — | D33 and D34 amended by ADR 0022: skill learning is a second `WalletPort::spend` caller with its own refund path. |
| — | D39 added with ADR 0023: the backend skills feature owns course progress, linear pricing, unbounded levels and real-time waits from level 101. |
| — | D40 added with ADR 0024: the backend `za` feature resolves two-dice bets with core-owned randomness and wallet writes; D33 and D34 now include its stake and return callers. |
| — | D41 added with ADR 0025: the backend `bank` feature owns regular saving, fixed deposits and loans, accrues lazily on the account's IANA timezone, and moves wallet money only through `WalletPort`. D27 gains the stored timezone; D33 and D34 gain the bank callers. |
| — | D42 added with ADR 0026: the backend `za` feature hosts blackjack with an in-memory per-account round, a 3:2 natural, dealer peek/stand rules, split/double and one settlement credit. D33 and D34 gain the blackjack callers. |
