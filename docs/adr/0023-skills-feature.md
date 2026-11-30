# ADR 0023 — Skills: a learnable catalogue with unbounded levels

- **Status:** accepted
- **Date:** 2026-11-22
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The cafe has effects as data under ADR 0017 and a payout-rate target under
ADR 0021, but no feature that lets a player acquire or improve those effects.
The player needs courses that are learned with money, whose level grows without
a cap, and whose higher levels begin to cost real-world time.

Without a decision, level numbering, price growth, wait timing and where a
paid-but-pending level is stored would be chosen independently by each caller.

## Decision

1. A backend `skills` feature owns a static catalogue of fifteen real-world
   course and certificate entries, each with a default base cost of 10,000 Ks.
2. An account's owned level starts at `0`; the first learnable level is `1`.
   Level `0` means the course has never been learned.
3. The price of reaching level *L* is `base_cost × L`. A course-specific base
   cost may be authored later without changing the formula.
4. The level-1 effect of a course is repeated for every owned level: level *L*
   contributes *L* times each authored value. No level cap is applied.
5. Levels `1..=100` take effect on payment. Reaching level *N* where `N >= 101`
   takes `(N - 100) × 10` minutes of real-world time.
6. A paid level at or above 101 is stored as `pending_level` with its Unix
   start second. A later `skills.list_skills` or `skills.learn_skill` call
   completes it once the wait has elapsed. A second learn call during the wait
   answers `skills.learning_in_progress`.
7. Skill effects are stored and scaled in `core::effects`. A `PayoutPercent`
   effect is an additive point value under ADR 0021. No feature consumes a
   skill effect to change cafe income in this iteration.
8. Learning uses `WalletPort::spend` and the refund path defined in ADR 0022.
9. Progress lives in the `skill_progress` table in the shared SQLite file. The
   skills feature creates that table with `IF NOT EXISTS` and never writes the
   shared migration version.
10. The feature exposes `skills.list_skills` and `skills.learn_skill`. It emits
    no event of its own.

## Consequences

**Positive**

- One catalogue and one progress table serve every course.
- Price and effect growth are linear and easy to reason about.
- Real-world waits survive a restart because the pending level is persisted.
- New courses can be added without changing code outside the skills domain.

**Negative**

- The catalogue is code, so adding a course needs a code change.
- Level counts can grow very large; effect values saturate at the arithmetic
  boundary instead of wrapping.
- Completing a timed level is lazy; the UI sees the new level only on its next
  read.
- The cafe does not yet consume the effects, so learning a payout skill has no
  visible income effect in this iteration.

## Rules enforced

1. `src-tauri/src/features/skills/domain/catalogue.rs` contains exactly the
   fifteen shipped courses with their authored effects.
2. `level_cost(base_cost, level)` multiplies the base by the level and answers
   `skills.cost_unavailable` on overflow.
3. `wait_seconds(level)` returns `0` for levels through `100` and
   `(level - 100) * 600` above that.
4. A pending level is never stored without a start timestamp, and a start
   timestamp is never stored without a pending level.
5. `skills.learn_skill` spends before saving progress and refunds once when the
   save fails.
6. `SkillEntryDto.effects` carries the authored values already scaled to the
   owned level.
7. No file under `src/features/` imports or calls the skills feature in this
   iteration.
8. No file under `src-tauri/src/features/cafe/` reads skill progress in this
   iteration.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Store levels in market-owned item rows | Courses are not inventory items and have no remaining cups |
| Generate course definitions from a database table | The catalogue is fixed game data, not player state |
| Increase price by a flat step unrelated to level | User chose base cost multiplied by level |
| Cap levels at 100 | User chose unbounded levels |
| Make the UI own the countdown | Real-world time is authoritative on the backend |
| Apply payout effects directly in the cafe in this task | User chose a separate iteration for cafe consumption |
