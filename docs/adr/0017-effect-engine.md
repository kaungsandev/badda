# ADR 0017 — Effects: one domain-scoped definition shared by every future business

- **Status:** accepted
- **Date:** 2026-11-20
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

Every market product carries an effect that stays active while the item exists:
plus and minus values, flat amounts, percentages and chances. The catalogue
ships today; the player's own business arrives later. More businesses are
expected after that.

If the effect shape is written against cafe stats, a second business either
renames the fields or duplicates the whole structure. If effects carry
behaviour, the catalogue stops being data. If resolved values are stored, they
go stale as soon as a product is added or removed.

The randomness port (ADR 0013) lives in the cafe feature, so a kernel module
cannot call it without creating a feature-to-feature dependency.

## Decision

1. `core::effects` declares `EffectDefinition` with exactly these fields:
   `id`, `domain`, `target`, `operation`, `value`, `chance_percent`,
   `stacking`, `condition`.
2. `domain` is an enum. The only member in this iteration is `Cafe`. Adding a
   business adds a member; it never adds or renames a field.
3. `target` is an enum. Members in this iteration: `DrinkQuality`, `BrewSpeed`,
   `WasteChance`, `SalePrice`.
4. `operation` is `Flat` or `Percent`. `value` is a signed `i32`, so minus
   effects are ordinary values, not a separate flag.
5. `chance_percent` is `0..=100`. `100` always applies, `0` never applies.
6. `stacking` is `Add`, `Max` or `Unique`, resolved per `(domain, target)`:
   `Add` sums, `Max` keeps the signed value with the largest magnitude,
   `Unique` keeps the first in declaration order.
7. A consumer evaluates one domain only. Effects of another domain are skipped,
   never reported as errors.
8. `condition` is nullable and is `None` for every definition in this
   iteration. A non-null condition requires a new ADR.
9. Percent values are resolved by the consuming feature against its own base
   stat. The core stores no derived value.
10. Chance is decided by the caller: `core::effects::roll_applies(chance_percent, roll)`
    with a uniform `roll` in `0..100`, produced from that feature's own
    `RandomSource` (ADR 0013). The kernel holds no generator.
11. One effect set per product model. Several copies of the same product extend
    lifespan only and never multiply its effect.
12. Nothing evaluates effects in this iteration. Definitions ship as data and
    no command or service calls the resolver.

## Consequences

**Positive**

- One structure serves every future business; the market catalogue does not
  change shape when a second business arrives.
- A product can carry effects for several domains without a schema change.
- The kernel stays dependency-free, so the shape is verifiable by reading.
- Chance and randomness stay with the feature that owns the rule.

**Negative**

- `domain` and `target` are enums, so a new business or a new stat edits the
  kernel.
- With no evaluator, the definitions are unverified until the first consumer
  exists.
- A reserved `condition` field invites interpretation that the ADR has to
  constrain.
- Percent and flat values are resolved separately by each consumer, so two
  consumers can order the operations differently.

## Rules enforced

1. `src-tauri/src/core/effects.rs` imports no `tauri`, no `serde`, no
   `rusqlite` and no feature module.
2. `EffectDefinition.domain` and `EffectDefinition.target` are enums; a new
   business or stat is added there and nowhere else.
3. Effect resolution exists only in `core::effects`; no feature reimplements
   it.
4. Product definitions reference effects as values; no product stores a
   resolved number.
5. `core::effects` declares no random source; the chance roll arrives as an
   argument.
6. No command and no service calls the resolver in this iteration.
7. A product's effect list is static data; no command mutates it.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Cafe-specific fields on each product | A second business would duplicate or rename the structure |
| A free-form JSON effect blob | No static checking, no shared vocabulary |
| Applying effects during the cafe part-time shift | The shift is not the player's business; lifespan and effects belong to the future shop |
| A trait per effect (`trait Effect`) | Behaviour cannot be authored as catalogue data |
| Storing resolved stats in the database | Derived values go stale on every catalogue edit |
| Calling `RandomSource` from the kernel | The port lives in a feature; the kernel must not depend on one |
| Multiplying effects by owned copies | Buying five grinders would multiply a quality bonus five times |
