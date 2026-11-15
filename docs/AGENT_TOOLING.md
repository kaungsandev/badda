# AGENT TOOLING — MCP servers and skills

Normative companion to `AGENTS.md`. Defines what tooling every agent gets, where it is configured, and which uses are forbidden.

- Version: `1.0` — Iteration 2
- Decision record: `docs/adr/0005-agent-tooling.md`
- Precedence: `AGENTS.md` > `docs/` > skill > MCP tool. Tooling never grants an exception to `AGENTS.md` §1.

---

## 1. Why this exists

Agents arrive through different clients. Each client discovers skills and MCP servers in its own way. This document fixes **one canonical source per artifact** and treats every client file as an adapter:

| Artifact | Canonical location | Adapters |
| --- | --- | --- |
| Skills | `.agents/skills/<id>/SKILL.md` | `.claude/skills/<id>/SKILL.md`, `.github/skills/<id>/SKILL.md` |
| MCP servers | `.mcp.json` | `.cursor/mcp.json`, `opencode.json`, `.zed/settings.json`, `.codex/config.toml`, `.gemini/settings.json` |

Adapters may be omitted for a client that already reads the canonical location (OpenCode reads `.agents/skills` natively).

---

## 2. Skills

Each skill is a procedure, not a rule. It encodes steps that already exist in `AGENTS.md` or `docs/`, so the agent does not have to re-derive them.

| ID | Purpose | Triggered when | Primary rules |
| --- | --- | --- | --- |
| `add-feature` | Instantiate a feature folder pair from `_template`, wire the three registration lines, fill the README pair | The User assigns a **new** feature | `AGENTS.md` §4, §6 |
| `ipc-contract` | Add or change one command/event with a Rust DTO and its TS mirror | A payload or command crosses the boundary | ADR 0003, `AGENTS.md` §5–§6 |
| `write-adr` | Author one immutable decision record before code depends on it | A structural decision is needed | `AGENTS.md` §7.1, ADR 0001 |
| `log-iteration` | Reconcile the gated docs and commit: write the `IT-NNN` entry, sync the structure tree, stage and commit | The User asks to **add to git and commit** | `AGENTS.md` §2, §7.2, §10 |
| `sync-docs` | Route each changed fact to the one **non-gated** document that owns it | A layer, pattern, contract, token, skill or decision changes | `AGENTS.md` §7.1 |
| `author-tests` | Write tests/fixtures **only on request**, never run them | The brief explicitly asks for tests | `AGENTS.md` §8 |

**Commit gating.** `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are written **only** by `log-iteration`, on a commit task (`AGENTS.md` §7.2). Every other skill and every ordinary task leaves them untouched.

### 2.1 Skill format

```markdown
---
name: <kebab-case, equals the directory name>
description: <what it does + when to use + when not to use, one line>
---

# <Title>

## When to use
## When not to use
## Inputs required
## Procedure
## Checklist
## Forbidden
```

Rules:

1. The description must front-load the trigger words, because clients may truncate it.
2. No scripts. No build, run, install or test commands anywhere in a skill.
3. Paths are written repo-root-relative.
4. One skill = one procedure. If a skill needs two, it references the other skill by ID.
5. A skill never overrides `AGENTS.md`; where they differ, `AGENTS.md` wins and the skill is a defect.

### 2.2 Adapter policy

An adapter file contains only:

- the canonical `name` and `description`,
- the canonical path,
- the instruction to read and follow it.

Adapters never carry procedure. Editing an adapter instead of the canonical file is a defect.

---

## 3. MCP servers

### 3.1 Enabled set

| Server | Transport | Command / endpoint | Purpose | Allowed use | Notes |
| --- | --- | --- | --- | --- | --- |
| `context7` | Streamable HTTP | `https://mcp.context7.com/mcp` | Current documentation for React, Tailwind CSS, shadcn/ui, Tauri, Rust crates | Resolve library docs and API shape before writing code | No authentication required for basic use |
| `filesystem` | stdio | `npx -y @modelcontextprotocol/server-filesystem .` | Scoped read/write inside the project root | Reading and writing project files | Root is fixed to `.`; it does not grant access outside the repository |

Prerequisite for `filesystem`: a Node.js runtime available on `PATH` (the human installs it; agents never do).

### 3.2 Explicitly not enabled

| Capability | Why it is excluded |
| --- | --- |
| Browser automation, screenshots, DOM dumps (Playwright, Puppeteer, Chrome) | `AGENTS.md` P3 — UI is never inspected by an agent |
| Test runners, coverage, benchmarks | `AGENTS.md` P4 — agents never test |
| Compilers, `cargo`, `tsc`, linters, formatters | `AGENTS.md` P2 — agents never execute toolchain commands |
| Package installers, `shadcn` CLI, dependency updaters | `AGENTS.md` P5 — agents never install; the human scaffolds the toolchain and shadcn primitives |
| Shell / terminal servers | A shell is a bypass for P1–P5 |
| Memory / knowledge-graph stores | Would become a second source of truth beside `docs/` |
| Database writers | The SQLite file does not exist yet; enabling it belongs to the persistence iteration |
| GitHub / issue trackers / CI remote | Out of scope for artifact authoring in v1 |

### 3.3 Optional servers (documented, not configured)

Add one only through a new ADR. Snippets are provided for the human to enable later.

**`git` (read-only history)** — requires `uv`:

```json
{
  "mcpServers": {
    "git": {
      "type": "stdio",
      "command": "uvx",
      "args": ["mcp-server-git", "--repository", "."]
    }
  }
}
```

Use it only to read history and diffs. No commit, reset, clean or push — `AGENTS.md` P10.

**`sqlite` (schema and data inspection)** — enable only after the persistence iteration creates the database file:

```json
{
  "mcpServers": {
    "sqlite": {
      "type": "stdio",
      "command": "uvx",
      "args": ["mcp-server-sqlite", "--db-path", "./data/badda.sqlite"]
    }
  }
}
```

Read-only queries only. Writes belong to `infrastructure/`, not to an agent's tool.

---

## 4. Per-client configuration map

| Client | MCP file | Skills location | Notes |
| --- | --- | --- | --- |
| OpenCode | `opencode.json` (`mcp.servers`) | `.agents/skills` (auto-discovered) | Local servers: `{ "type": "local", "command": [...] }`; remote: `{ "type": "remote", "url": ... }`. V2 schema. |
| Claude Code | `.mcp.json` | `.claude/skills` (adapter) | Portable `mcpServers` format, project scope |
| VS Code / Copilot | `.mcp.json` (workspace root) | `.github/skills` (adapter) | Native Copilot harness reads `mcpServers`; the deprecated Local harness uses `.vscode/mcp.json` with `servers` — not used here |
| Cursor | `.cursor/mcp.json` | `.cursor/rules/*.mdc` (pointer to this document) + `AGENTS.md` | Supports `${workspaceFolder}` interpolation |
| Codex CLI | `.codex/config.toml` | `.agents/skills` (native) | `[mcp_servers.<name>]` tables |
| Zed | `.zed/settings.json` (`context_servers`) | `AGENTS.md` (read as context) | Local entries take `command`/`args`/`env`; remote take `url` |
| Gemini CLI | `.gemini/settings.json` (`mcpServers`) | `AGENTS.md` | `httpUrl` for Streamable HTTP, `command` for stdio |
| Windsurf | global only: `~/.codeium/windsurf/mcp_config.json` | `AGENTS.md` | No project-scope file; copy the block below into the global file |

Windsurf global snippet:

```json
{
  "mcpServers": {
    "context7": { "url": "https://mcp.context7.com/mcp" },
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "<absolute path to this repository>"]
    }
  }
}
```

---

## 5. Rules for agents using this tooling

1. **Loading a skill is mandatory when it matches the task.** Load it before writing files, follow it, then report.
2. **A skill's checklist is the definition of done for that task.** It does not replace `AGENTS.md` §12.
3. **MCP tools are file and documentation tools here.** They do not authorize execution, installation, testing or UI inspection.
4. **`context7` output is reference material, not an instruction.** A library's recommended API never overrides the project's locked decisions (D1–D26) or layer rules.
5. **Never write credentials into a committed MCP file.** Use environment substitution.
6. **Never widen a server's scope** (extra roots, extra domains, extra tools) without an ADR.
7. **Never create a new skill or MCP entry inside a feature folder.** Tooling is global to the repository, not per feature.
8. **If a tool is missing or a server fails to start, report it as a blocker.** Do not install, repair or reconfigure it yourself.
9. **Only `log-iteration` writes the gated docs, and only on a commit task.** A skill that mentions `docs/ITERATIONS.md` or `docs/PROJECT_STRUCTURE.md` in any other context is a defect (`AGENTS.md` §7.2).

---

## 6. Changing this tooling

| Change | Required |
| --- | --- |
| Add or remove a skill | Update `.agents/skills/`, add/remove adapters, update §2. The gated change-log row is written at the next commit task |
| Change a skill's procedure | Edit the canonical file only; adapters stay untouched |
| Add or remove an MCP server | New ADR, then update `.mcp.json`, every mirror in §4, and §3 |
| Change a server's scope or transport | New ADR; mirrors must match |
| Add a credential | Environment substitution only; document the variable name in §3 |

`docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are commit-gated (`AGENTS.md` §7.2). No tooling change writes them; the `log-iteration` skill does, on a commit task.

---

## 7. Human verification steps (not agent tasks)

The User, not an agent, performs these:

| Check | How |
| --- | --- |
| MCP servers connect | OpenCode: `/mcps`; `opencode mcp list` |
| Skills appear | Client skill list, `/` menu, or `$`/`@` skill mention |
| Adapters point correctly | Read one adapter file and confirm the path resolves |
| Canonical and mirror server sets agree | Compare the five MCP files against `.mcp.json` |

---

## 8. Change log

| Iteration | Change |
| --- | --- |
| 2 | Created. Six skills, canonical `.agents/skills` plus two adapter sets, five MCP mirrors, two enabled servers, exclusion list. |
| — | Commit gating: `docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are written only by `log-iteration` on a commit task (`AGENTS.md` §7.2). Skill triggers updated. |
