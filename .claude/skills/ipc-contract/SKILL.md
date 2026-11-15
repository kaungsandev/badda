---
name: ipc-contract
description: Define or change one IPC contract between the UI and the Rust core - a Tauri command, an event, or both - keeping the Rust DTO as the single source of truth and the TypeScript mirror field-for-field. Use when adding a command or event, changing a payload, or defining the request/response shape of a feature. Do not use for internal refactors that do not cross the IPC boundary.
---

# Location adapter

The authoritative instructions for this skill live at `.agents/skills/ipc-contract/SKILL.md`.

Read that file and follow it exactly. `AGENTS.md` overrides it on any conflict.

This adapter exists only because this client discovers skills in its own directory.
Edit the canonical file, never this copy.