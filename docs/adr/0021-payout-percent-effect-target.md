# ADR 0021 — PayoutPercent: a cafe payout-rate effect target

- **Status:** accepted
- **Date:** 2026-11-22
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

ADR 0017 fixed `EffectDefinition` with `target` as an enum whose members were
`DrinkQuality`, `BrewSpeed`, `WasteChance` and `SalePrice`. Its rule 2 allows a
new stat to be added to that enum without adding or renaming a field. The skills
feature gives the player permanent, unbounded payout bonuses: each level adds
the same number of percentage points to the cafe's base 1% payout rate, and the
bonus still applies when the shift is abandoned or the target is missed.

Without a target for this stat, the cafe would need a second effect structure or
a payout-specific branch outside `core::effects`, and the meaning of "level 101"
would be ambiguous between a multiplier, a bounded chance and an additive rate.

## Decision

1. Add `PayoutPercent` to `EffectTarget` in `core::effects`; add no other target
   and no field to `EffectDefinition`.
2. `PayoutPercent` belongs to `EffectDomain::Cafe`.
3. Its `operation` is `Flat`. `value` is the number of percentage points added
   to the base 1% rate; it is not a multiplier and is not capped at 100.
4. Its `stacking` is `Add`: points from every active `PayoutPercent` definition
   are summed.
5. A skill at level *L* contributes *L* points. Level 101 contributes 101
   points, so the effective cafe rate is 102% and the payout is
   `revenue × 102 / 100`.
6. The effective rate is `1 + Σ points` percent. Payout is
   `floor(revenue × effective rate / 100)`; when the shift is abandoned or
   fewer cups than the target were served, that result is then halved with a
   second floor. The bonus therefore changes the halved payout too.
7. `chance_percent` and `condition` keep the meaning given in ADR 0017. Chance
   is rolled by the consuming feature; the kernel holds no random source.
8. Resolution of this target stays in `core::effects` under ADR 0017 rule 3.
   The cafe consumes the resolved rate; no feature computes its own payout
   formula.

## Consequences

**Positive**

- One target serves any number of payout skills, and levels grow without a cap.
- The bonus is a player asset: it survives a missed target and an early exit
  because it is applied to the rate before the halving branch.
- `EffectDefinition` keeps its eight fields; the change is one enum member.

**Negative**

- Editing the kernel enum requires every consumer to handle the new variant.
- Unbounded levels can produce very large rates; arithmetic must saturate at
  the boundary instead of wrapping.
- Rate composition remains feature-owned for non-flat operations, so two
  consumers could still order operations differently (already recorded in ADR
  0017).

## Rules enforced

1. `src-tauri/src/core/effects.rs` declares `EffectTarget::PayoutPercent` and
   `as_str()` maps it to `"payout_percent"`.
2. `src-tauri/src/core/effects.rs` imports no `tauri`, `serde`, `rusqlite` and
   no feature module.
3. No `PayoutPercent` definition stores a multiplier; `value` is added to the
   base 1 as percentage points.
4. The cafe payout path reads the resolved rate from `core::effects` and
   contains no second payout formula.
5. The below-target or abandoned halving runs after the rate is applied.
6. Level-to-value mapping is one point per level; no code caps the value at 100.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| A payout-rate field on `Shift` | Duplicates the effect structure and ties the bonus to one shift |
| Multiplier `payout × (level / 100)` | User chose additive percentage points on the rate |
| Reuse `SalePrice` | Sale price changes revenue; this target changes the payout rate |
| Cap the value at 100 | Levels are unbounded by decision |
| Apply the bonus only at or above the target | Learned skills are permanent player assets |
