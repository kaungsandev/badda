/** UI-side product data mapped from the market IPC DTOs. */
export type MarketEffect = {
  readonly id: string
  readonly domain: string
  readonly target: string
  readonly operation: string
  readonly value: number
  readonly chancePercent: number
  readonly stacking: string
  readonly condition: string | null
}

export type MarketProduct = {
  readonly id: string
  readonly name: string
  readonly category: string
  readonly price: number
  readonly lifespanCups: number
  readonly brews: readonly string[]
  readonly effects: readonly MarketEffect[]
}

export type MarketPurchase = {
  readonly balance: number
  readonly itemId: string
}
