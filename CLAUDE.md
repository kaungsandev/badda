# CLAUDE.md

This project's binding rules for all AI agents live in **`AGENTS.md`** at the repository root.

Read `AGENTS.md` before doing anything. It is normative and overrides editor, tool and model defaults.

Quick summary of its hard constraints:

- Never run, build, install, test or visually inspect the application. Author files only.
- One task = one single responsibility, assigned by the User. Never start the next iteration.
- One folder pair per feature: `src/features/<kebab>/` and `src-tauri/src/features/<snake>/`.
- No imports between feature internals. Cross-feature use goes through `core` traits or events.
- Never propose alternatives or improvements unless asked. Implement what the docs specify.
- Follow `docs/PROJECT_STRUCTURE.md` for layers and patterns, `docs/PROJECT_SPECIFICATION.md` for locked decisions.
- Load the matching skill from `.agents/skills/` before writing files (`add-feature`, `ipc-contract`, `write-adr`, `log-iteration`, `sync-docs`, `author-tests`).
- Report at the end of every task (`AGENTS.md` §10). `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are **commit-gated**: they are written only when the User asks to add the work to git and commit.