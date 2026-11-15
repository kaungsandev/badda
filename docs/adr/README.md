# Architecture Decision Records

One file per structural decision, numbered sequentially, immutable once accepted.
A decision is changed by adding a new ADR that supersedes the old one — never by editing the old one.

| ADR | Title | Status |
| --- | --- | --- |
| 0001 | Feature-isolated modular monolith | accepted |
| 0002 | Tauri v2 shell with a Rust core | accepted |
| 0003 | IPC contract: commands, events, DTO mirroring, error envelope | accepted |
| 0004 | State ownership: one slice per feature on each side | accepted |
| 0005 | Agent tooling: portable skills and a constrained MCP set | accepted |
| 0006 | Color system: five families, tokens only | accepted |
| 0007 | Local player accounts: UUID identity, Argon2id, per-user game folder | accepted |
| 0008 | Icon source: `lucide-react`, inherited colour, accessible labelling | accepted |
| 0009 | Account directory: read-only `auth.list_users` | accepted |
| 0010 | User account deletion | accepted |
| 0011 | Ding notifications for primary actions | superseded by ADR-0012 |
| 0012 | Ding built-in sound behavior | accepted |

## Format

Copy `docs/templates/adr.md`. Required sections: Status, Context, Decision, Consequences, Rules enforced, Supersedes / Superseded by.

## Process

1. The User assigns a decision that is not covered by an existing ADR.
2. The agent writes the ADR **before** any code.
3. The User approves.
4. Implementation follows; the ADR is referenced from `docs/PROJECT_STRUCTURE.md` or `docs/PROJECT_SPECIFICATION.md`.
