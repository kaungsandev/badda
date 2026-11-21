# Feature — `inventory` (Rust)

## Responsibility

Owns the products a player has bought (ADR 0018): one row per purchased copy,
per account, with the cups or uses it has left. The market grants a copy through
`core::traits::InventoryPort`.

Lifespan is stored, not consumed: no command decrements `remaining_cups` in this
iteration.

## Storage

The inventory opens its own connection to the database file the `auth` feature
created and creates one table with `CREATE TABLE IF NOT EXISTS`. It never writes
`PRAGMA user_version` and never touches the auth migration registry.

| Item | Value |
| --- | --- |
| File | `<app-data>/badda.sqlite3` |
| Table | `owned_items` |
| Columns | `id TEXT PRIMARY KEY NOT NULL`, `user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE`, `product_id TEXT NOT NULL`, `remaining_cups INTEGER NOT NULL CHECK (remaining_cups >= 0)`, `acquired_at TEXT NOT NULL` |
| Written by | `InventoryPort::grant`, once per purchase |
| Read by | `inventory.list_items` |
| Display data | Not stored: name, price, total lifespan and effects come from the market catalogue |

Deleting an account deletes its owned items through the foreign key. The
inventory connection enables foreign keys, so the cascade runs there.

`acquired_at` is a fixed-width millisecond timestamp, so two grants in the same
session keep their order.

## Public surface

| Export | Kind | Consumer |
| --- | --- | --- |
| `commands::list_items::list_items` | Tauri command | `app::ipc` |
| `dto::{ListItemsRequestDto, OwnedItemDto, OwnedItemsDto}` | wire types | `commands`, TS mirror |
| `InventoryHandle` | mounted state type | `app::state`, commands |
| `state(app)` | constructor | `app::state::mount` |
| `register(builder)` | builder hook | `features::register` |

`InventoryState` implements `core::traits::InventoryPort` with
`grant(user_id, product_id, lifespan_cups)`. The market reaches the inventory
only through that port and never imports `features::inventory`.

## Commands

| Id | Request | Response |
| --- | --- | --- |
| `inventory.list_items` | `{ request: { userId } }` | `{ ok: true, data: { items: OwnedItemDto[] } }` |

`OwnedItemDto` is `{ id, userId, productId, remainingCups }`. Items are ordered
newest first. The UI joins them with `market.list_products` for names, prices
and effects.

## Error codes

| Code | Raised when |
| --- | --- |
| `core.storage_unavailable` | The inventory database cannot be read or an owned item cannot be restored |

## Events

None. A grant is answered synchronously to the market service; the UI reads the
list on demand.

## Rules

| Rule | Where |
| --- | --- |
| A row stores `product_id` and `remaining_cups` only | `domain/owned_item.rs`, `infrastructure/database.rs` |
| A newly granted row starts at its full lifespan | `domain/owned_item.rs` |
| A lifespan of `0` is rejected before storage | `domain/owned_item.rs` |
| The inventory is the only writer of `owned_items` | `infrastructure/` |
| The inventory never reads or writes `wallet_balances` | entire folder |
| The inventory never decrements lifespan in this iteration | no command writes `remaining_cups` |
| The inventory never writes the schema version | `infrastructure/database.rs` |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `list_items.rs` — deserialise, one service call, return the DTO |
| `dto/` | `owned_item_dto.rs` — request, item and list wire types |
| `service/` | `inventory_service.rs` — grant and list use cases |
| `domain/` | `owned_item.rs` (entity), `ports.rs` (`InventoryRepository`); no `rusqlite`, no `tauri`, no `std::fs` |
| `infrastructure/` | `database.rs` (connection + table), `sqlite_inventory_repository.rs` (queries) |
| `mod.rs` | façade: `InventoryPort` implementation, `InventoryHandle`, `state()`, `register()` |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| One SQLite connection behind a mutex | `infrastructure/sqlite_inventory_repository.rs` | process |
| Service and repository | `service/inventory_service.rs` | process |

Mounted once in `app::state::mount`, after `auth` has opened the same database
file, so the `users` table exists when the inventory table is created.

## Not implemented

- No lifespan consumption, no item deletion at `0` cups and no equipping.
- No effects are evaluated here; effects belong to the owner domain (ADR 0017).
- No inventory screen; the frontend folder holds the DTO mirror and API client.
- No tests, fixtures or benchmarks.
