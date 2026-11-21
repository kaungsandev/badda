import { useCallback, useEffect, useRef } from 'react'

import { listProducts, purchaseProduct } from '../api/client'
import { describeMarketFailure } from '../model/failure'
import { useMarketStore } from '../model/store'
import type { MarketProduct } from '../model/types'
import {
  finishPurchaseNotification,
  notifyMarketFailure,
  startPurchaseNotification,
} from '../lib/notifications'

/**
 * Loads the catalogue and sequences purchases for the signed-in account.
 * The wallet balance itself is owned and refreshed by the wallet feature.
 */
export function useMarket(userId: string | null) {
  const products = useMarketStore((state) => state.products)
  const isLoading = useMarketStore((state) => state.isLoading)
  const loadError = useMarketStore((state) => state.loadError)
  const purchasingProductId = useMarketStore((state) => state.purchasingProductId)
  const setProducts = useMarketStore((state) => state.setProducts)
  const setIsLoading = useMarketStore((state) => state.setIsLoading)
  const setLoadError = useMarketStore((state) => state.setLoadError)
  const setPurchasingProductId = useMarketStore((state) => state.setPurchasingProductId)
  const isMounted = useRef(false)
  const loadGeneration = useRef(0)
  const isPurchaseRunning = useRef(false)

  useEffect(() => {
    isMounted.current = true

    return () => {
      isMounted.current = false
      loadGeneration.current += 1
    }
  }, [])

  const reload = useCallback(async () => {
    const generation = ++loadGeneration.current
    setIsLoading(true)
    setLoadError(null)

    try {
      const nextProducts = await listProducts()

      if (isMounted.current && loadGeneration.current === generation) {
        setProducts(nextProducts)
      }
    } catch (failure) {
      const message = describeMarketFailure(failure)

      if (isMounted.current && loadGeneration.current === generation) {
        setLoadError(message)
        notifyMarketFailure(message)
      }
    } finally {
      if (isMounted.current && loadGeneration.current === generation) {
        setIsLoading(false)
      }
    }
  }, [setIsLoading, setLoadError, setProducts])

  useEffect(() => {
    void reload()
  }, [reload])

  const buy = useCallback(
    async (product: MarketProduct) => {
      if (userId === null || isPurchaseRunning.current) {
        return
      }

      isPurchaseRunning.current = true
      setPurchasingProductId(product.id)
      const notificationId = startPurchaseNotification(product.name)

      try {
        await purchaseProduct(userId, product.id)
        finishPurchaseNotification(notificationId, 'success', `${product.name} purchased`)
      } catch (failure) {
        finishPurchaseNotification(
          notificationId,
          'error',
          describeMarketFailure(failure),
        )
      } finally {
        isPurchaseRunning.current = false
        setPurchasingProductId(null)
      }
    },
    [setPurchasingProductId, userId],
  )

  return {
    products,
    isLoading,
    loadError,
    purchasingProductId,
    reload,
    buy,
  }
}
