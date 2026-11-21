import { create } from 'zustand'

import type { MarketProduct } from './types'

type MarketStore = {
  readonly products: readonly MarketProduct[]
  readonly isLoading: boolean
  readonly loadError: string | null
  readonly purchasingProductId: string | null
  setProducts: (products: readonly MarketProduct[]) => void
  setIsLoading: (isLoading: boolean) => void
  setLoadError: (loadError: string | null) => void
  setPurchasingProductId: (productId: string | null) => void
}

export const useMarketStore = create<MarketStore>()((set) => ({
  products: [],
  isLoading: true,
  loadError: null,
  purchasingProductId: null,
  setProducts: (products) => set({ products }),
  setIsLoading: (isLoading) => set({ isLoading }),
  setLoadError: (loadError) => set({ loadError }),
  setPurchasingProductId: (purchasingProductId) => set({ purchasingProductId }),
}))
