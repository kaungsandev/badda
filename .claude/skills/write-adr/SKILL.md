---
name: write-adr
description: Author one Architecture Decision Record in docs/adr/ from docs/templates/adr.md, numbered sequentially and immutable once accepted, before any code that depends on the decision. Use when a structural decision is needed - a new pattern, layer, dependency, contract change, folder layout change or exception to AGENTS.md. Do not use for ordinary scoped tasks already covered by an existing ADR.
---

# Location adapter

The authoritative instructions for this skill live at `.agents/skills/write-adr/SKILL.md`.

Read that file and follow it exactly. `AGENTS.md` overrides it on any conflict.

This adapter exists only because this client discovers skills in its own directory.
Edit the canonical file, never this copy.