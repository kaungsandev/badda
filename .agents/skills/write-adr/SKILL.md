---
name: write-adr
description: Author one Architecture Decision Record in docs/adr/ from docs/templates/adr.md, numbered sequentially and immutable once accepted, before any code that depends on the decision. Use when a structural decision is needed - a new pattern, layer, dependency, contract change, folder layout change or exception to AGENTS.md. Do not use for ordinary scoped tasks already covered by an existing ADR.
---

# Write an ADR

## When to use

- A new pattern, layer, module boundary, dependency, crate, plugin, capability or contract change is required.
- An existing rule must be bent.
- Two normative documents conflict and the User has chosen a resolution.

## When not to use

- Work already covered by ADR 0001–0005.
- Implementation detail inside one feature that changes no boundary.

## Procedure

1. **Find the next number.** List `docs/adr/`, take the highest `NNNN`, add one. Never reuse or leave gaps.
2. **Check for a conflicting ADR.** If one exists, the new record must say `Supersedes: ADR-NNNN` and the old file must gain only a status line change — never rewrite its body.
3. **Copy `docs/templates/adr.md`.**
4. **Write the five required sections.**
   - **Context** — the forces, and what becomes ambiguous without a decision. No advocacy.
   - **Decision** — imperative rules, not prose about intent.
   - **Consequences** — positive and negative, both mandatory. A record with no negative consequences is incomplete.
   - **Rules enforced** — numbered, each checkable by reading files. Never "run the tests to confirm".
   - **Rejected alternatives** — table, one line of reasoning each.
5. **State the status.** `proposed` until the User approves; then `accepted` with the date.
6. **Register it** in `docs/adr/README.md` (one table row).
7. **Reference it** from the document it constrains: a §-link in the feature README, `docs/THEME.md`, `docs/AGENT_TOOLING.md` or the decision table in `docs/PROJECT_SPECIFICATION.md`. Never from `docs/PROJECT_STRUCTURE.md` — that document is commit-gated (`AGENTS.md` §7.2); the link is added at the next commit task.
8. **Report** and stop. The iteration entry is commit-gated and is not written here.

## Rules

- One decision per record. Two decisions → two records.
- File name: `NNNN-kebab-case-title.md`.
- Accepted records are immutable. Corrections are new records.
- Rules must be verifiable statically. Nothing may require execution.
- No recommendations beyond the decision itself.

## Checklist

- [ ] number is the next free one
- [ ] status set correctly
- [ ] all five sections present
- [ ] rules are imperative and static-checkable
- [ ] at least one negative consequence recorded
- [ ] registered in `docs/adr/README.md`
- [ ] referenced from the constrained non-gated document
- [ ] no iteration entry written (commit-gated, `AGENTS.md` §7.2)

## Forbidden

- Editing an accepted ADR's body.
- Writing an ADR after the code it governs.
- Using the ADR to propose work the User has not assigned.
