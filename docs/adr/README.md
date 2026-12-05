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
| 0008 | Icon source: `lucide-react`, inherited colour, accessible labelling | superseded by ADR-0020 |
| 0009 | Account directory: read-only `auth.list_users` | accepted |
| 0010 | User account deletion | accepted |
| 0011 | Ding notifications for primary actions | superseded by ADR-0012 |
| 0012 | Ding built-in sound behavior | accepted |
| 0013 | Randomness: `rand` behind a domain port | accepted |
| 0014 | Cafe shift: in-memory state simulated lazily on poll | accepted |
| 0015 | Wallet: one balance per player, credited by the core at shift close | accepted (amended by ADR-0016) |
| 0016 | Wallet: `spend` is the second write path, used only by a purchase | superseded by ADR-0022 |
| 0017 | Effects: one domain-scoped definition shared by every future business | accepted |
| 0018 | Market and inventory: the market sells, the inventory owns | accepted |
| 0019 | Menu vocabulary: cafe drink base ids live in `core` | accepted |
| 0020 | Cafe option artwork: static SVG assets | accepted |
| 0021 | PayoutPercent: cafe payout-rate effect target | accepted |
| 0022 | Wallet spend callers: market purchases and skill learning | accepted (supersedes ADR-0016) |
| 0023 | Skills: a learnable catalogue with unbounded levels | accepted |
| 0024 | Za dice game: core-owned dice, wallet stakes and fixed multipliers | accepted |
| 0025 | Bank: regular saving, fixed saving, loans and local-day accrual | accepted |
| 0026 | Za blackjack game: in-memory hand, split/double, dealer rules and wallet settlement | accepted |

## Format

Copy `docs/templates/adr.md`. Required sections: Status, Context, Decision, Consequences, Rules enforced, Supersedes / Superseded by.

## Process

1. The User assigns a decision that is not covered by an existing ADR.
2. The agent writes the ADR **before** any code.
3. The User approves.
4. Implementation follows; the ADR is referenced from `docs/PROJECT_STRUCTURE.md` or `docs/PROJECT_SPECIFICATION.md`.
