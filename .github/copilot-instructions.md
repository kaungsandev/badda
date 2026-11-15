# GitHub Copilot instructions

The normative rules for this repository are in **`AGENTS.md`** at the repository root. Read it fully before generating any code, and follow it over any model or editor default.

Non-negotiable points:

1. Never run, build, install, test, or visually inspect the application. Produce files only.
2. One task at a time, one responsibility, assigned by the User. Do not continue into the next iteration.
3. Feature isolation: `src/features/<kebab>/` and `src-tauri/src/features/<snake>/` are self-contained. Never import another feature's internals.
4. Layer rules: `commands → service → domain ← infrastructure`; only `api/` calls `invoke`; only `infrastructure/` touches SQL or the filesystem; `domain/` has no `tauri`, no `serde` logic, no async runtime.
5. Do not suggest alternative libraries, patterns or structures. Implement the recorded design.
6. Use the naming table in `AGENTS.md` §6 and the structure in `docs/PROJECT_STRUCTURE.md`.
7. Load the matching skill from `.agents/skills/` before writing files. Skills are procedures; `AGENTS.md` overrides them.
8. Use only the MCP servers listed in `docs/AGENT_TOOLING.md`. Never add, enable or reconfigure one.
9. Report completed work per `AGENTS.md` §10. `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are commit-gated: write them only when the User asks to add to git and commit.
