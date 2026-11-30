# Feature — `skills` (backend)

## Responsibility

Owns the catalogue of learnable courses and each account's level in them
(ADR 0023). A course is a real-world-style certificate or skillset; every level
multiplies the course's level-1 effect by the level number, without a cap.
Learning costs money from the player's wallet.

The feature stores effects as data. Making a PayoutPercent effect change the
cafe payout belongs to a separate iteration in the cafe feature (ADR 0021).
Payments use the wallet debit and refund path shared with the market
(ADR 0022).

## Commands

| Kind | Id | Request | Response |
| --- | --- | --- | --- |
| command | `skills.list_skills` | `{ userId }` | `{ skills: SkillEntryDto[] }` |
| command | `skills.learn_skill` | `{ userId, skillId }` | `{ skill: SkillEntryDto }` |

Both commands return the standard `{ ok, data } | { ok, error }` envelope
(ADR 0003). No event is emitted by this feature. The `wallet:balance_changed`
event is emitted by the wallet when a learning payment debits the account.

## Errors

| Code | Meaning |
| --- | --- |
| `skills.unknown_skill` | The id is not in the catalogue |
| `skills.learning_in_progress` | A paid level is still waiting for its real-world time |
| `skills.cost_unavailable` | The price of the level overflows |
| `skills.level_unavailable` | The next level cannot be represented |
| `skills.clock_unavailable` | The system clock is before the Unix epoch |
| `wallet.insufficient_funds` | The account cannot afford the level |
| `core.storage_unavailable` | A skill-progress read or write failed |

## Rules

| Rule | Source |
| --- | --- |
| Fifteen courses ship; each has a 10,000 Ks base cost | `domain/catalogue.rs` |
| Cost of level *L* is `base cost × L` | `domain/skill.rs` |
| Levels through 100 take effect on payment | `domain/skill.rs` |
| Reaching level 101 takes 10 real minutes, 102 takes 20, and so on | `domain/skill.rs` |
| A pending level is completed by the next list or learn call | `service/skill_service.rs` |
| Effects are scaled to the owned level in `core::effects` | `core/effects.rs`, `dto/skill_dto.rs` |
| A failed progress write refunds the payment | `service/skill_service.rs`, ADR 0022 |
| The wallet is debited only through `WalletPort` | `core/traits.rs`, `service/skill_service.rs`, ADR 0022 |

## Persistence

One table, `skill_progress`, in the shared `badda.sqlite3` file:

| Column | Meaning |
| --- | --- |
| `user_id` | Account that owns the row; cascades on account deletion |
| `skill_id` | Stable catalogue id |
| `level` | Highest level owned, `0` when never learned |
| `pending_level` | Level being learned, nullable |
| `pending_started_at` | Unix seconds when the wait began, nullable |

The table is created with `IF NOT EXISTS` in `infrastructure/database.rs`, the
same way the wallet and inventory tables are created. The shared migration
registry's `PRAGMA user_version` is not written by this feature.

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| One SQLite connection behind a mutex | `infrastructure/sqlite_skill_repository.rs` | process |
| Service and state handle | `mod.rs` | process |

## Layers

| Layer | Files |
| --- | --- |
| `domain/` | `catalogue.rs`, `skill.rs`, `skill_id.rs`, `ports.rs` |
| `infrastructure/` | `database.rs`, `sqlite_skill_repository.rs` |
| `service/` | `skill_service.rs` — list and learn use cases |
| `dto/` | `skill_dto.rs` — wire types, no domain types on the wire |
| `commands/` | `list_skills.rs`, `learn_skill.rs` — thin handlers |
| `mod.rs` | state construction and `register()` |

## Not implemented

- No cafe consumer: PayoutPercent points are stored and scaled but no payout
  reads them yet.
- No UI feature, no screen and no skill commands in the frontend.
- No skill-specific base costs yet; all courses use the 10,000 Ks default.
- No events, no history of purchases, no refund command.
- No tests, fixtures or benchmarks.
