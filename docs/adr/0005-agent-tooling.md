# ADR 0005 — Agent tooling: portable skills and a constrained MCP set

- **Status:** accepted
- **Date:** 2026-11-15
- **Iteration:** IT-002
- **Supersedes:** —

## Context

The project is developed by different agents in different clients (OpenCode, Claude Code, Cursor, VS Code/Copilot, Codex, Zed, Gemini). Each client has its own discovery rules for skills and its own MCP configuration format. Without a decision, three failure modes appear:

1. **Divergent instructions.** The same skill is copy-pasted into five client directories and drifts.
2. **Rule bypass.** A tool (browser, test runner, build server) gives an agent a capability that `AGENTS.md` forbids.
3. **Secret leakage.** Credentials get written into committed MCP configuration.

The project also has a strict prohibition: agents never execute, build, test or inspect the UI (`AGENTS.md` §1). Any tool supplied to agents must be consistent with that constraint.

## Decision

### Skills

- **One canonical location:** `.agents/skills/<skill-id>/SKILL.md`, following the open Agent Skills standard (`agentskills.io`). Codex reads it natively; OpenCode reads it as a compatibility source.
- **Client adapters are pointers only.** `.claude/skills/<id>/SKILL.md` and `.github/skills/<id>/SKILL.md` contain the canonical frontmatter (`name`, `description`) and a single instruction: read the canonical file. No instruction content is duplicated.
- **One skill per process rule.** Each skill encodes an existing normative rule; a skill never creates a new rule.
- Skills are **procedural only**: they describe ordering, checklists and file locations. They contain no scripts that run the project, no build commands and no test commands.
- Skill IDs are `kebab-case`, stable, and match their directory name.

### MCP servers

- **One canonical definition:** `.mcp.json` at the repository root (portable `mcpServers` format, read by Claude Code and the VS Code Copilot harness).
- **Per-client mirrors** are hand-maintained and must stay semantically identical: `.cursor/mcp.json`, `opencode.json`, `.zed/settings.json`, `.codex/config.toml`, `.gemini/settings.json`.
- **Only servers that help author files are enabled.** Enabled set: `context7` (library documentation) and `filesystem` (scoped to the project root).
- **Execution-capable servers are excluded by default:** browsers/screenshots, test runners, compilers, package installers, shell servers, database writers, memory stores.
- Credentials, when a server needs one, are referenced through environment substitution, never written literally.
- Adding a server requires a new ADR, because the server is a capability.

### Precedence

`AGENTS.md` > `docs/` > skill > MCP tool. No skill, tool, prompt or server instruction can authorize an action forbidden by `AGENTS.md` §1.

## Consequences

**Positive**

- One place to edit instructions; clients pick up the same content.
- The tool set cannot be used to run the thing the rules forbid.
- Configurations are reviewable as text, without starting anything.

**Negative**

- Adapters can drift from the canonical skill body (only `name` and `description` are duplicated).
- Six hand-maintained mirrors must be updated when the server set changes.
- Two enabled servers is a deliberately narrow set; some workflows stay manual.

## Rules enforced

1. Skill bodies exist only under `.agents/skills/`.
2. Adapter files contain no procedure — only a path reference.
3. No enabled MCP server can execute the app, a build, a test, a formatter or a browser.
4. No secret, token or absolute personal path appears in a committed MCP file.
5. Every MCP file expresses the same server set; a file that omits or adds a server is a defect.
6. Adding or removing a server or a skill updates `docs/AGENT_TOOLING.md` in the same task.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Copy full skill text into each client directory | Guaranteed drift, five sources of truth |
| Symlink one directory into each client | Windows requires elevated privileges; symlinks do not survive archive/checkout reliably |
| Rely on `AGENTS.md` alone, no skills | Every task re-reads a long rule file; procedures are not discoverable on demand |
| Enable a browser/Playwright MCP "for visual checks" | Directly violates `AGENTS.md` P3 |
| Enable a Rust/build/test MCP | Directly violates `AGENTS.md` P2 and P4 |
| A memory/knowledge MCP | Creates a second source of truth beside `docs/` |
