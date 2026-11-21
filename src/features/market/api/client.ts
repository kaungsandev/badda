import { invokeCommand } from '@/lib/ipc'

import type { MarketEffect, MarketProduct, MarketPurchase } from '../model/types'
import type {
  EffectDto,
  ProductDto,
  ProductListDto,
  PurchaseDto,
  PurchaseRequestDto,
} from './types'

/** Command ids of the `market` feature. */
export const MARKET_COMMANDS = {
  listProducts: 'market.list_products',
  purchase: 'market.purchase',
} as const

function toMarketEffect(dto: EffectDto): MarketEffect {
  return {
    id: dto.id,
    domain: dto.domain,
    target: dto.target,
    operation: dto.operation,
    value: dto.value,
    chancePercent: dto.chancePercent,
    stacking: dto.stacking,
    condition: dto.condition,
  }
}

function toMarketProduct(dto: ProductDto): MarketProduct {
  return {
    id: dto.id,
    name: dto.name,
    category: dto.category,
    price: dto.price,
    lifespanCups: dto.lifespanCups,
    brews: [...dto.brews],
    effects: dto.effects.map(toMarketEffect),
  }
}

function toMarketPurchase(dto: PurchaseDto): MarketPurchase {
  return { balance: dto.balance, itemId: dto.itemId }
}

/** The static market catalogue. */
export async function listProducts(): Promise<readonly MarketProduct[]> {
  const dto = await invokeCommand<ProductListDto>(MARKET_COMMANDS.listProducts)

  return dto.products.map(toMarketProduct)
}

/** Purchases one catalogue product for the account. */
export async function purchaseProduct(
  userId: string,
  productId: string,
): Promise<MarketPurchase> {
  const request: PurchaseRequestDto = { userId, productId }
  const dto = await invokeCommand<PurchaseDto>(MARKET_COMMANDS.purchase, { request })

  return toMarketPurchase(dto)
}
