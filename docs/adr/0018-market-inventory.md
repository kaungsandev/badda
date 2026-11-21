# ADR 0018 — Market and inventory: the market sells, the inventory owns

- **Status:** accepted
- **Date:** 2026-11-20
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The player buys products from a market; bought products appear in the inventory
and carry a lifespan that expires per cup. The catalogue and the owned copies
are different concerns: one is static data with prices, the other is rows that
belong to one account and will later be consumed by the player's own business.

Placing both in one feature would give that feature two responsibilities and
would make the inventory unusable by any other consumer. Placing the catalogue
inside the inventory would reverse the dependency, because the market needs the
catalogue to price a purchase.

The display data of a product (name, total lifespan, effects) must not be copied
into the owned rows, or a catalogue edit would leave two versions of the same
fact.

## Decision

1. Two feature pairs: `src/features/market/` ↔
   `src-tauri/src/features/market/` sells; `src/features/inventory/` ↔
   `src-tauri/src/features/inventory/` owns purchased copies.
2. The market catalogue is static data in
   `src-tauri/src/features/market/data/catalogue.rs` as
   `pub static PRODUCTS: [...]`. No storage, no runtime mutation, no seeding.
3. Prices are whole Myanmar Kyats (MMK), the game currency. The catalogue stores
   the final price; there is no currency field and no runtime conversion.
4. A product definition carries `id`, `name`, `category`
   (`Bean` | `Ground` | `Equipment` | `Consumable`), `price`, `lifespan_cups`,
   `brews` (the cafe base ids the device can brew, empty when it brews nothing)
   and `effects` (ADR 0017).
5. `core::traits::InventoryPort` exposes
   `grant(user_id, product_id, lifespan_cups) -> AppResult<OwnedItemId>`. The
   inventory implements it, the market consumes it, `app::state` injects it.
6. Owned rows live in
   `owned_items(id TEXT PRIMARY KEY NOT NULL, user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE, product_id TEXT NOT NULL, remaining_cups INTEGER NOT NULL CHECK (remaining_cups >= 0), acquired_at TEXT NOT NULL)`
   in `<app-data>/badda.sqlite3`, created by the inventory infrastructure with
   `CREATE TABLE IF NOT EXISTS`. The auth migration registry and
   `PRAGMA user_version` are not touched.
7. A purchase is `market.purchase { userId, productId }`: resolve the product,
   reject an unknown id, `WalletPort::spend` (ADR 0016), then
   `InventoryPort::grant`, then answer the new balance and the created item id.
8. Lifespan is not consumed in this iteration. A row is deleted when
   `remaining_cups` reaches `0`; the decrement arrives with the player's shop
   and no command writes it now.
9. Owned rows store `product_id` only. Name, total lifespan, effects and price
   are read from the market catalogue; the inventory duplicates none of them.
10. `market.list_products` returns the static catalogue. `market.purchase` is
    the only money-moving command. `inventory.list_items { userId }` returns the
    account's rows.
11. The market never reads or writes `owned_items` except through
    `InventoryPort`; the inventory never reads or writes `wallet_balances`.
12. Starting state: an account with no purchases has no rows. Nothing is seeded.

## Consequences

**Positive**

- Buying and owning evolve separately; a later shop or kitchen reads the same
  inventory without going through the market.
- Adding a product is a data edit in one file.
- Lifespan has exactly one owner and one table.
- No display fact is stored twice, so a catalogue edit is immediately visible.

**Negative**

- A purchase spans two features and two tables; ADR 0016's compensation path is
  the price of that.
- Showing an inventory item requires two reads: the row and the catalogue entry.
- Two feature pairs and two command namespaces exist for one visible flow.
- The inventory cannot answer "what is this item" without the market catalogue.

## Rules enforced

1. `src-tauri/src/features/market/` contains no SQL and no reference to
   `owned_items`.
2. `src-tauri/src/features/inventory/` contains no reference to
   `wallet_balances` and stores no price.
3. `PRODUCTS` is a `static`; no command mutates it.
4. `market.purchase` calls `spend` before `grant`, never the reverse.
5. A product id absent from `PRODUCTS` answers a validation error and moves no
   money.
6. `owned_items` is created only in
   `src-tauri/src/features/inventory/infrastructure/database.rs`, which never
   writes `PRAGMA user_version`.
7. No command decrements `remaining_cups` in this iteration.
8. Prices are integers; no `f64` price and no currency field exist in the
   catalogue.
9. `inventory/` imports no module of `market/` and the reverse is also true.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| One `shop` feature owning catalogue, money and items | Three responsibilities in one folder; the inventory could not be reused |
| The inventory imports the market catalogue | Cross-feature import, forbidden by §4.2; the UI joins the two reads instead |
| Copying name and price into `owned_items` | Two sources of truth that drift on a catalogue edit |
| Storing the catalogue in SQLite | Static data; storage adds a migration and a write path for no benefit |
| Consuming lifespan now | Lifespan is consumed by the player's own shop, which does not exist yet |
| Converting currency at runtime | The exchange rate is an authoring input; the catalogue stores the final Kyat price |
| The market writing `owned_items` directly | The inventory owns its table; the port is the boundary |
