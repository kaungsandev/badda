/**
 * Wire types of the `market` feature.
 *
 * Every type here mirrors a Rust DTO under
 * `src-tauri/src/features/market/dto/` field-for-field (ADR 0003). The Rust
 * side is the source of truth: this file never gains a field it does not have.
 */

/** One effect of a product. Mirrors `EffectDto` (ADR 0017). */
export type EffectDto = {
  id: string
  /** Business the target belongs to: `cafe` today. */
  domain: string
  /** Stat the effect moves: `drink_quality`, `brew_speed`, `waste_chance`, `sale_price`. */
  target: string
  /** `flat` or `percent`. */
  operation: string
  value: number
  chancePercent: number
  /** `add`, `max` or `unique`. */
  stacking: string
  condition: string | null
}

/** One catalogue entry. Mirrors `ProductDto` (ADR 0018). */
export type ProductDto = {
  id: string
  name: string
  /** `bean`, `ground`, `equipment` or `consumable`. */
  category: string
  /** Final price in whole Myanmar Kyats. */
  price: number
  lifespanCups: number
  /** Cafe base ids the device can brew; empty when it brews nothing. */
  brews: string[]
  effects: EffectDto[]
}

/** Response of `market.list_products`. Mirrors `ProductListDto`. */
export type ProductListDto = {
  products: ProductDto[]
}

/** Request of `market.purchase`. Mirrors `PurchaseRequestDto`. */
export type PurchaseRequestDto = {
  userId: string
  productId: string
}

/** Response of `market.purchase`. Mirrors `PurchaseDto`. */
export type PurchaseDto = {
  balance: number
  itemId: string
}
