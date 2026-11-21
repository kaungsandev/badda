# Feature — `market` (Rust)

## Responsibility

Sells cafe supplies (ADR 0018): beans, ground coffee,
paper cups and equipment. The catalogue is static data with final prices in
whole Myanmar Kyats. A purchase debits the wallet through `core::traits::WalletPort`
(ADR 0016) and grants one owned copy through `core::traits::InventoryPort`.
The market owns no storage and writes no table.

## Catalogue

`data/catalogue.rs` holds `PRODUCTS`, a static array of 20 entries. Adding a
product is an edit in that file: no storage, no runtime mutation, no seeding.

| Group | Products | Price (MMK) | Lifespan |
| --- | --- | --- | --- |
| Whole bean | 100 / 300 / 500 cups | 85,000 / 240,000 / 375,000 | 100 / 300 / 500 cups |
| Coarse ground | 100 / 300 / 500 cups | 80,000 / 225,000 / 350,000 | 100 / 300 / 500 cups |
| Fine ground | 100 / 300 / 500 cups | 90,000 / 255,000 / 400,000 | 100 / 300 / 500 cups |
| Paper cups | 50 / 100 / 300 / 500 | 12,000 / 22,000 / 60,000 / 95,000 | one cup per cup |
| Manual Grinder | — | 110,000 | 1,000 cups |
| Hot Water Kettle | — | 149,000 | 10,000 cups |
| Brewing Machine | — | 439,000 | 5,000 cups |
| Pour-over Dripper | — | 110,000 | 300 cups |
| French Press | — | 146,000 | 250 cups |
| Moka Pot | — | 128,000 | 425 cups |
| Cold-brew Maker | — | 139,000 | 250 cups |

`brews` names the cafe base ids a device can brew, using `core::menu`
(ADR 0019). The Brewing Machine, Pour-over Dripper and French Press brew
`brew` and `black_coffee`; the Moka Pot brews the seven espresso-family drinks;
the Cold-brew Maker brews `cold_brew` and `signature_iced_coffee`. The grinder
and the kettle brew nothing.

Every catalogue entry carries effects as data (ADR 0017): target, flat value,
`100` chance and additive stacking. Buying a larger bag extends lifespan and
never multiplies its effect. Nothing evaluates effects yet.

## Public surface

| Export | Kind | Consumer |
| --- | --- | --- |
| `commands::list_products::list_products` | Tauri command | `app::ipc` |
| `commands::purchase::purchase` | Tauri command | `app::ipc` |
| `dto::{EffectDto, ProductDto, ProductListDto}` | wire types | `commands`, TS mirror |
| `dto::{PurchaseRequestDto, PurchaseDto}` | wire types | `commands`, TS mirror |
| `MarketHandle` | mounted state type | `app::state`, commands |
| `state(wallet, inventory)` | constructor | `app::state::mount` |
| `register(builder)` | builder hook | `features::register` |

## Commands

| Id | Request | Response |
| --- | --- | --- |
| `market.list_products` | none | `{ ok: true, data: { products: ProductDto[] } }` |
| `market.purchase` | `{ request: { userId, productId } }` | `{ ok: true, data: { balance, itemId } }` |

`ProductDto` carries `id`, `name`, `category` (`bean`, `ground`, `equipment`,
`consumable`), `price`, `lifespanCups`, `brews` and `effects`.

`market.purchase` is the only money-moving command. An id absent from the
catalogue answers `market.unknown_product` and moves no money. A short balance
answers `wallet.insufficient_funds`. A grant failure refunds the debit and
answers the original failure.

## Error codes

| Code | Raised when |
| --- | --- |
| `market.unknown_product` | The product id is not in the catalogue |
| `wallet.insufficient_funds` | The account cannot afford the product |
| `core.storage_unavailable` | The wallet or inventory storage operation fails |

## Events

None of its own. A successful debit emits `wallet:balance_changed` from the
wallet feature (ADR 0016), which updates the sidebar without a market event.
Catalogue listing and each valid purchase retry queued refunds; an unknown
product is rejected before money moves. A successful refund emits the same
wallet event.

## Rules

| Rule | Where |
| --- | --- |
| The catalogue is a `static`; no command mutates it | `data/catalogue.rs` |
| Prices are whole MMK; no currency field and no runtime conversion | `data/catalogue.rs`, `domain/product.rs` |
| A purchase is `spend`, then `grant`, never the reverse | `service/market_service.rs` |
| A failed grant is followed by exactly one refund attempt | `service/market_service.rs` |
| A failed refund stays queued and is retried on catalogue listing or before a valid purchase | `service/market_service.rs` |
| The market holds no SQL and never touches `owned_items` or `wallet_balances` | entire folder |
| The catalogue's drink ids come from `core::menu` | `data/catalogue.rs` |
| One effect set per product model; several copies never multiply it | `data/catalogue.rs` |

## Layers

| Layer | Files |
| --- | --- |
| `commands/` | `list_products.rs`, `purchase.rs` — deserialise, one state call, return the DTO |
| `dto/` | `product_dto.rs` (product + effect), `purchase_dto.rs` (request + result) |
| `service/` | `market_service.rs` — purchase flow and refund queue |
| `domain/` | `product.rs` — product and category, no I/O |
| `data/` | `catalogue.rs` — the static products and their effects |
| `mod.rs` | façade: `MarketState`, `MarketHandle`, `state()`, `register()` |

## Owned state

| State | Owner | Lifetime |
| --- | --- | --- |
| The catalogue | `data/catalogue.rs` | process (static) |
| The queue of refunds whose credit failed | `service/market_service.rs` | process |

Mounted once in `app::state::mount`, after the wallet and the inventory, because
a purchase needs both ports.

## Not implemented

- No lifespan consumption and no item deletion.
- No effect evaluation; effects are stored data only.
- No stock, quantity limits, discounts or restocking.
- No tests, fixtures or benchmarks.
