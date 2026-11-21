# Feature — `market` (UI)

## Responsibility

Presents cafe supplies from the Rust market catalogue and lets the signed-in
player purchase them (ADR 0018).

## Current state

The screen lists one responsive horizontal card per product with its category,
lifespan, brew capabilities, effects and price. Product artwork remains a
placeholder. The hook loads the catalogue and coordinates purchases through the
market feature's Zustand slice; the wallet balance is owned by the wallet
feature.

## Public surface

`index.ts` exports `MarketScreen` for the application route.

## Commands and events

The commands live in the Rust core (see
`src-tauri/src/features/market/README.md`). `api/client.ts` wraps them through
`src/lib/ipc`; it is the only file in this feature that calls `invoke`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `market.list_products` | none | `{ ok: true, data: { products: ProductDto[] } }` |
| command | `market.purchase` | `{ request: { userId, productId } }` | `{ ok: true, data: { balance, itemId } }` |
| event | — | none | — |

No market event exists. A successful purchase or a retried refund emits
`wallet:balance_changed` from the wallet feature, which is where the sidebar
listens.

## DTO mirror

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0003):

| Type | Rust source |
| --- | --- |
| `EffectDto` | `dto/product_dto.rs` |
| `ProductDto`, `ProductListDto` | `dto/product_dto.rs` |
| `PurchaseRequestDto`, `PurchaseDto` | `dto/purchase_dto.rs` |

Enum fields travel as their stable strings (`bean`, `ground`, `equipment`,
`consumable`, `cafe`, `flat`, `percent`, `add`, `max`, `unique`) so the UI
mirrors no Rust discriminant.

## Error codes

| Code | Meaning |
| --- | --- |
| `market.unknown_product` | The product id is not in the catalogue; no money moved |
| `wallet.insufficient_funds` | The account cannot afford the product |
| `core.storage_unavailable` | The wallet or inventory storage operation fails |

## Owned state

The market Zustand slice owns the loaded catalogue and purchase/loading status.
The catalogue is static in the core and owned copies belong to the `inventory`
feature.

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `MarketScreen.tsx` — product list and horizontal cards |
| `hooks/` | `useMarket.ts` — catalogue loading and purchase orchestration |
| `api/` | `types.ts` (DTO mirror), `client.ts` (typed command wrappers and DTO mapping) |
| `model/` | `types.ts` (market view types), `store.ts` (market slice), `failure.ts` |
| `lib/` | `format.ts`, `notifications.ts` |
| `index.ts` | exports `MarketScreen` |

## Not implemented

- Showing owned items; that belongs to the `inventory` feature.
- Effect evaluation and lifespan consumption.
- No tests.
