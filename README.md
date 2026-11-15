# badda

Cross-platform desktop game — React + Tailwind CSS + shadcn/ui on the surface, Rust core underneath, hosted by Tauri v2.

**Read in this order:**

1. `AGENTS.md` — binding rules for every AI agent (any editor, tool or model).
2. `docs/PROJECT_SPECIFICATION.md` — product scope, locked technical decisions, iteration protocol.
3. `docs/PROJECT_STRUCTURE.md` — directory map, layer rules, dependency matrix, naming.
4. `docs/AGENT_TOOLING.md` — MCP servers and skills available to every agent and client.
5. `docs/THEME.md` — the five color families and the token rules.
6. `docs/ITERATIONS.md` — append-only record of what was assigned and produced (commit-gated: written when the User asks to commit).

## Agent tooling

Portable, client-agnostic, committed:

| Artifact | Canonical | Adapters |
| --- | --- | --- |
| Skills | `.agents/skills/<id>/SKILL.md` | `.claude/skills/`, `.github/skills/` (pointers) |
| MCP servers | `.mcp.json` | `.cursor/mcp.json`, `opencode.json`, `.zed/settings.json`, `.codex/config.toml`, `.gemini/settings.json` |

Enabled servers: `context7` (library docs) and `filesystem` (project root only). No browser, build, test or install tooling — see ADR 0005.

## State of the repository

| Side | State |
| --- | --- |
| UI (`src/`) | `package.json`, Vite, TypeScript, Tailwind v4, shadcn primitives, the `auth` start page, the `home` screen with the collapsible sidebar shell, the `auth` command gateway |
| Core (`src-tauri/`) | Tauri v2 scaffold (`Cargo.toml`, `build.rs`, `tauri.conf.json`, capabilities, `lib.rs`/`main.rs`, `core/`, `app/`), the `auth` backend: SQLite accounts, Argon2id hashes, per-account game folder, two commands |

Dependencies are declared in `package.json` and `Cargo.toml` but not installed;
no lockfile is committed yet. Binary app icons are not committed: `bundle.icon`
is empty until you generate them.

## Run the app

```sh
pnpm install
pnpm tauri dev
```

`pnpm tauri dev` starts Vite, compiles the Rust core and opens the desktop
window. `pnpm dev` alone serves the UI in a browser, where `invoke` is absent and
no command works. `pnpm tauri build` produces the installer; it needs the icons
that `pnpm tauri icon <png>` generates into `src-tauri/icons/`.

Player data is written outside the repository: `<app-data>/badda.sqlite3` and
`<app-data>/users/<uuid>/`, where `<app-data>` is the OS application data
directory for `com.badda.app`.

## Golden rules (short form)

- One folder pair per feature: `src/features/<kebab>/` + `src-tauri/src/features/<snake>/`.
- No feature imports another feature's internals.
- UI → `api` → IPC → `commands` → `service` → `domain` ← `infrastructure`.
- The User assigns iterations, verifies everything, and owns all testing.
- Agents write files. Agents never run, build, test or inspect the app.
