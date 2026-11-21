# Feature — `inventory` (UI)

## Responsibility

Defines the UI-side contract for reading owned products (ADR 0018): one entry
per purchased copy, with the cups or uses it has left. Rows live in the Rust
core (`src-tauri/src/features/inventory/`); names, prices, total lifespan and
effects come from the market catalogue.

## Current state

No screen, hook or model is implemented in this scope. The folder contains the
DTO mirror and typed API client for the Rust command.

## Public surface

`index.ts` currently exports nothing.

## Commands and events

The command lives in the Rust core (see
`src-tauri/src/features/inventory/README.md`). `api/client.ts` wraps it through
`src/lib/ipc`; it is the only file in this feature that calls `invoke`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `inventory.list_items` | `{ request: { userId } }` | `{ ok: true, data: { items: OwnedItemDto[] } }` |
| event | — | none | — |

No inventory event exists; the list is read on demand.

## Error codes

| Code | Meaning |
| --- | --- |
| `core.storage_unavailable` | The inventory database cannot be read or an owned item cannot be restored |

## DTO mirror

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0003):

| Type | Rust source |
| --- | --- |
| `OwnedItemDto`, `OwnedItemsDto` | `dto/owned_item_dto.rs` |
| `ListItemsRequestDto` | `dto/owned_item_dto.rs` |

An owned row carries `id`, `userId`, `productId` and `remainingCups` only. The
UI joins `productId` with `market.list_products` for every display fact; the
inventory stores none of them.

## Owned state

None yet. The owned rows belong to the Rust core.

## Layers

| Layer | Files |
| --- | --- |
| `api/` | `types.ts` (DTO mirror), `client.ts` (typed command wrapper) |
| `index.ts` | exports nothing yet |

## Not implemented

- The inventory screen, its hook and its model.
- Consuming lifespan and removing an item at `0` cups.
- Evaluating the effects an owned item carries.
- No tests.
