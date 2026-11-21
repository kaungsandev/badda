/**
 * Wire types of the `inventory` feature.
 *
 * Every type here mirrors a Rust DTO under
 * `src-tauri/src/features/inventory/dto/` field-for-field (ADR 0003). The Rust
 * side is the source of truth: this file never gains a field it does not have.
 */

/** One owned copy. Mirrors `OwnedItemDto` (ADR 0018). */
export type OwnedItemDto = {
  id: string
  userId: string
  productId: string
  /** Cups or uses left. The market catalogue holds the total lifespan. */
  remainingCups: number
}

/** Request of `inventory.list_items`. Mirrors `ListItemsRequestDto`. */
export type ListItemsRequestDto = {
  userId: string
}

/** Response of `inventory.list_items`. Mirrors `OwnedItemsDto`. */
export type OwnedItemsDto = {
  items: OwnedItemDto[]
}
