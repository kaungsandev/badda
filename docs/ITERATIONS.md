# ITERATIONS — append-only log

Rules:
- One entry per iteration assigned by the User.
- Entries are **never** edited, reordered or deleted. Corrections are new entries.
- An entry records facts: scope, files touched, public surface, decisions, blockers.
- No recommendations, no quality claims, no test results.

Template: `docs/templates/task-brief.md`

---

## IT-001 — Project structure, specification, agent rules

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Create the project structure and its governing documents only.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Repository skeleton (`src/`, `src-tauri/`, `docs/`) | created |
| Feature module skeleton on both sides (`_template`) | created |
| Shared kernels (`src/lib`, `src-tauri/src/core`) | created |
| Composition roots (`src/app`, `src-tauri/src/app`) | created |
| OS adapter folders (`src-tauri/src/platform/*`) | created |
| `AGENTS.md` rules for all agents | created |
| `docs/PROJECT_SPECIFICATION.md` | created |
| `docs/PROJECT_STRUCTURE.md` | created |
| ADR 0001–0004 | created |
| Document templates (`feature-brief`, `task-brief`, `adr`) | created |
| Agent rule pointers (`CLAUDE.md`, `.cursor/rules`, `.github/copilot-instructions.md`) | created |
| `.gitignore`, `.editorconfig`, `README.md` | created |

### Explicitly not done

- No toolchain files (`package.json`, `Cargo.toml`, `tauri.conf.json`, `vite.config.ts`, `tsconfig.json`, `components.json`).
- No source code, no components, no commands, no migrations.
- No dependency installation, no lockfiles.
- No build, no run, no test, no UI inspection.
- No gameplay feature. No game rules invented.

### Decisions recorded

D1–D20 in `docs/PROJECT_SPECIFICATION.md` §2. ADRs 0001–0004 in `docs/adr/`.

### Blockers for the next iteration

Q1–Q5 in `docs/PROJECT_SPECIFICATION.md` §8.1.

---

## IT-002 — Agent tooling: MCP servers and skills

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Add portable MCP and skill tooling that every agent, tool and editor can consume.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Canonical skills (6) in `.agents/skills/` | created |
| Claude Code adapters (6) in `.claude/skills/` | created |
| Copilot adapters (6) in `.github/skills/` | created |
| Canonical MCP set `.mcp.json` | created |
| MCP mirrors: `.cursor/mcp.json`, `opencode.json`, `.zed/settings.json`, `.codex/config.toml`, `.gemini/settings.json` | created |
| `docs/AGENT_TOOLING.md` | created |
| ADR 0005 | created |
| `AGENTS.md` §11 + precedence update | modified |
| `docs/PROJECT_SPECIFICATION.md` D21–D24 | modified |
| `docs/PROJECT_STRUCTURE.md` tree | modified |
| `README.md`, `CLAUDE.md`, `.github/copilot-instructions.md`, `.cursor/rules/00-agent-rules.mdc` | modified |
| `docs/adr/README.md` index | modified |

### Decisions recorded

ADR 0005. D21–D24.

### Explicitly not done

- No browser, test-runner, compiler, installer or shell MCP server was configured.
- No credentials or authenticated server was configured.
- `.vscode/mcp.json` not created: the workspace-root `.mcp.json` is the native Copilot path.
- Gemini and Windsurf entries were not verified against a running client.
- No skill contains executable scripts; no skill runs anything.

### Blockers for the next iteration

Q1–Q5 in `docs/PROJECT_SPECIFICATION.md` §8.1 remain open.

## IT-003 — Color theme

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Define the application color system from the five supplied colors.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| `src/styles/palette.css` — 5 families × 11 shades, 55 values | created |
| `src/styles/theme.css` — semantic tokens, light + dark, `@theme inline` bridge | created |
| `docs/THEME.md` — palette tables, semantic map, usage rules, static checks | created |
| ADR 0006 | created |
| `AGENTS.md` §5.4 design tokens | modified |
| `docs/PROJECT_SPECIFICATION.md` D25–D26 | modified |
| `docs/PROJECT_STRUCTURE.md` tree + log | modified |
| `docs/adr/README.md` index | modified |
| `README.md` read order | modified |

### Decisions recorded

ADR 0006. D25–D26.

Supplied hexes pinned at `ink-900` `#1a2634`, `pine-800` `#2d4a3e`, `blood-800` `#6b1c2a`, `stone-300` `#c9b896`, `paper-50` `#f5f0e6`. All 55 values are explicit hex literals in `palette.css`; nothing is computed at build time.

### Explicitly not done

- No `globals.css`, no Tailwind import, no `components.json` — those belong to the toolchain scaffold.
- No `--radius`, spacing or typography tokens.
- No contrast-ratio or visual verification; the User verifies.
- No component was written or restyled.

### Blockers for the next iteration

Q1–Q5 in `docs/PROJECT_SPECIFICATION.md` §8.1 remain open.

## IT-004 — Local authentication and account directory

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Deliver the first local authentication and account-directory version backed by SQLite and per-user game folders.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Tauri/React application scaffold, shell and Home route | created |
| Auth UI feature: account list, credential form, sign-in and registration | created |
| Rust auth feature: validation, Argon2id, SQLite repository and per-user folder adapter | created |
| `auth.list_users`, `auth.register_user`, `auth.sign_in` IPC contracts | created |
| ADR 0007 and ADR 0009 | recorded |

### Files

| Path | Action |
| --- | --- |
| `src/`, `src-tauri/`, `package.json`, `pnpm-lock.yaml`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | created |
| `src/features/auth/README.md`, `src-tauri/src/features/auth/README.md` | created |
| `src-tauri/migrations/0001_create_users.sql` | created |
| `docs/adr/0007-local-player-accounts.md`, `docs/adr/0009-account-directory.md` | created |

### Explicitly not done

- No gameplay or Home screen content.
- No tests, builds, or runtime checks.

### Decisions recorded

ADR 0007, ADR 0009; D27.

### Blockers for the next iteration

None.

## IT-005 — Password visibility control

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Add the custom password reveal toggle to the auth form.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Accessible password reveal/hide control | created |
| Auth feature documentation | modified |

### Files

| Path | Action |
| --- | --- |
| `src/features/auth/components/AuthScreen.tsx` | modified |
| `src/features/auth/README.md` | modified |

### Explicitly not done

- No other credential flow changes.

### Decisions recorded

None.

### Blockers for the next iteration

None.

## IT-006 — Auth command identifiers

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Align the Rust auth command names with the dotted identifiers invoked by the UI.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Rust identifiers for `auth.list_users`, `auth.register_user`, and `auth.sign_in` | modified |

### Files

| Path | Action |
| --- | --- |
| `src-tauri/src/features/auth/commands/list_users.rs` | modified |
| `src-tauri/src/features/auth/commands/register_user.rs` | modified |
| `src-tauri/src/features/auth/commands/sign_in.rs` | modified |

### Explicitly not done

- No Rust build or runtime checks.

### Decisions recorded

None.

### Blockers for the next iteration

None.

## IT-007 — Hide the native password reveal control

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Hide the browser-provided password reveal affordance while retaining the custom toggle.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Auth-specific CSS rule for the native reveal affordance | created |
| Auth form class and documentation | modified |

### Files

| Path | Action |
| --- | --- |
| `src/features/auth/components/AuthScreen.css` | created |
| `src/features/auth/components/AuthScreen.tsx` | modified |
| `src/features/auth/README.md` | modified |

### Explicitly not done

- No browser-specific visual checks.

### Decisions recorded

None.

### Blockers for the next iteration

None.

## IT-008 — Confirmed account deletion

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Add confirmed deletion of an account and its game folder.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| `auth.delete_user` request/response contract and registration | created |
| Service deletion attempt for account row and game folder | created |
| Account deletion confirmation and account-directory update | created |
| ADR 0010 and feature README updates | recorded |

### Files

| Path | Action |
| --- | --- |
| `src-tauri/src/core/error.rs`, `src-tauri/src/core/traits.rs`, `src-tauri/src/app/ipc/mod.rs` | modified |
| `src-tauri/src/features/auth/commands/delete_user.rs`, `src-tauri/src/features/auth/commands/mod.rs` | created / modified |
| `src-tauri/src/features/auth/dto/delete_user_dto.rs`, `src-tauri/src/features/auth/dto/mod.rs` | created / modified |
| `src-tauri/src/features/auth/domain/ports.rs`, `src-tauri/src/features/auth/service/auth_service.rs`, `src-tauri/src/features/auth/mod.rs` | modified |
| `src/features/auth/api/types.ts`, `src/features/auth/api/client.ts` | modified |
| `src/features/auth/hooks/useUserDirectory.ts`, `src/features/auth/hooks/useCredentialsForm.ts`, `src/features/auth/hooks/useStartAuthentication.ts` | modified |
| `src/features/auth/components/AuthScreen.tsx`, `src/features/auth/components/DeleteUserDialog.tsx` | modified / created |
| `src/features/auth/README.md`, `src-tauri/src/features/auth/README.md` | modified |
| `docs/adr/0010-user-account-deletion.md`, `docs/adr/README.md`, `docs/PROJECT_SPECIFICATION.md` | created / modified |

### Explicitly not done

- No account recovery or undo path.
- No tests or runtime checks.

### Decisions recorded

ADR 0010; D29.

### Blockers for the next iteration

None.

## IT-009 — Continue action icon

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Add an icon beside the auth Continue action.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Continue button icon | modified |
| Auth feature documentation | modified |

### Files

| Path | Action |
| --- | --- |
| `src/features/auth/components/AuthScreen.tsx` | modified |
| `src/features/auth/README.md` | modified |

### Explicitly not done

- No icons added to other primary actions.

### Decisions recorded

ADR 0008.

### Blockers for the next iteration

None.

## IT-010 — Ding primary-action notifications

- **Assigned by:** User
- **Date:** 2026-11-15
- **Single responsibility:** Integrate Ding notifications for auth submission and confirmed account deletion.
- **State:** completed

### Scope

| Item | Result |
| --- | --- |
| Ding React dependency and pnpm lock metadata | added |
| App-level toaster with built-in sound enabled | added |
| Loading, success and failure notifications for Continue and confirmed Delete | added |
| ADR 0011 and ADR 0012 | recorded |

### Files

| Path | Action |
| --- | --- |
| `package.json`, `pnpm-lock.yaml` | modified |
| `src/app/App.tsx` | modified |
| `src/features/auth/lib/notifications.ts` | created |
| `src/features/auth/hooks/useStartAuthentication.ts` | modified |
| `src/features/auth/components/AuthScreen.tsx`, `src/features/auth/components/DeleteUserDialog.tsx` | modified |
| `src/features/auth/README.md` | modified |
| `docs/adr/0011-ding-action-notifications.md`, `docs/adr/0012-ding-built-in-sound-behavior.md`, `docs/adr/README.md`, `docs/PROJECT_SPECIFICATION.md` | created / modified |

### Explicitly not done

- No notifications for selection, Cancel, password visibility, or other actions.
- No builds, tests, or runtime checks.
- **Approved exception:** User approved `pnpm add @yusufceng1z/ding-react`, overriding AGENTS.md P2 and P5 for this task only.

### Decisions recorded

ADR 0011 (superseded by ADR 0012), ADR 0012; D30.

### Blockers for the next iteration

None.

---
