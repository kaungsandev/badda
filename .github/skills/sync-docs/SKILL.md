---
name: sync-docs
description: Keep the non-gated documents true in the same task that changes what they describe - docs/PROJECT_SPECIFICATION.md, docs/AGENT_TOOLING.md, docs/THEME.md, docs/adr/ and the affected feature READMEs - routing each fact to the one document that owns it. Use when a task adds or changes a layer, pattern, contract, dependency, token, skill, server or locked decision. Do not use on docs/PROJECT_STRUCTURE.md or docs/ITERATIONS.md - those are commit-gated - and do not use to document unassigned plans.
---

# Location adapter

The authoritative instructions for this skill live at `.agents/skills/sync-docs/SKILL.md`.

Read that file and follow it exactly. `AGENTS.md` overrides it on any conflict.

This adapter exists only because this client discovers skills in its own directory.
Edit the canonical file, never this copy.