---
name: sync-docs
description: Keep the non-gated documents true in the same task that changes what they describe - docs/PROJECT_SPECIFICATION.md, docs/AGENT_TOOLING.md, docs/THEME.md, docs/adr/ and the affected feature READMEs - routing each fact to the one document that owns it. Use when a task adds or changes a layer, pattern, contract, dependency, token, skill, server or locked decision. Do not use on docs/PROJECT_STRUCTURE.md or docs/ITERATIONS.md - those are commit-gated - and do not use to document unassigned plans.
---

# Sync the living documents

Two documents are **commit-gated** (`AGENTS.md` §7.2): `docs/PROJECT_STRUCTURE.md` and `docs/ITERATIONS.md`. This skill never writes them. They are reconciled by `log-iteration`, on a task where the User asks to commit.

## Ownership map — one fact, one home

| Fact | Owner | Gated? |
| --- | --- | --- |
| Product scope, platforms, non-goals | `docs/PROJECT_SPECIFICATION.md` §1 | no |
| Locked technical decisions (D-numbers) | `docs/PROJECT_SPECIFICATION.md` §2 | no |
| Architecture shape, applied patterns | `docs/PROJECT_SPECIFICATION.md` §3 | no |
| IPC rules, envelope, naming | `docs/PROJECT_SPECIFICATION.md` §4, `docs/adr/0003` | no |
| Color families, tokens, usage rules | `docs/THEME.md` | no |
| Agent tooling (MCP servers, skills) | `docs/AGENT_TOOLING.md` | no |
| Why a structural choice was made | `docs/adr/` | no |
| Feature behaviour, commands, events, owned state | `src/features/<f>/README.md`, `src-tauri/src/features/<f>/README.md` | no |
| Folder tree, layer responsibilities, dependency matrix | `docs/PROJECT_STRUCTURE.md` §1–§4 | **yes** |
| What was committed, when | `docs/ITERATIONS.md` | **yes** |

If a fact seems to belong in two places, it belongs in one and is linked from the other.

## Procedure

1. **List what changed** in the task: files, contracts, decisions, dependencies, tokens, skills, servers.
2. **Match each change to its owner** using the table. No match → ask the User, do not invent a new document.
3. **Skip every gated row.** A folder or feature-contract change is recorded in the commit task, not here.
4. **Edit the owner only.** Add a change-log row where the document has one.
5. **Update the feature README pair** if the public surface changed.
6. **Verify statically**: read back the edited sections.
7. **Report only the files you changed**, and name the gated documents as intentionally deferred.

## Rules

- Present tense, factual, no marketing.
- No future promises: the roadmap lives only in the User's assignments.
- No duplicated tables. Link instead.
- A new pattern without an ADR reference is a defect.
- A stale structure tree is **expected** between a task and the next commit task; it is not a defect to fix here.

## Checklist

- [ ] every edited fact has exactly one owner
- [ ] new decisions have D-numbers and/or an ADR
- [ ] feature README pair updated
- [ ] change-log rows added to the non-gated documents that have one
- [ ] `docs/PROJECT_STRUCTURE.md` untouched
- [ ] `docs/ITERATIONS.md` untouched
- [ ] no duplicated fact introduced

## Forbidden

- Editing `docs/PROJECT_STRUCTURE.md` or `docs/ITERATIONS.md`.
- Documenting behaviour nobody asked to document.
- Writing "recommended", "best practice", "should consider".
- Documenting unassigned work.
