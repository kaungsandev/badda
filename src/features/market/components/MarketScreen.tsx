import { PackageOpen } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Card, CardContent, CardDescription } from '@/components/ui/Card'
import type { ScreenProps } from '@/types/navigation'

import { useMarket } from '../hooks/useMarket'
import { describeEffect, formatLabel, formatPrice } from '../lib/format'
import type { MarketProduct } from '../model/types'

type ProductCardProps = {
  readonly product: MarketProduct
  readonly isPurchaseInProgress: boolean
  readonly isPurchasing: boolean
  readonly isSignedIn: boolean
  readonly onBuy: (product: MarketProduct) => void
}

function ProductCard({
  product,
  isPurchaseInProgress,
  isPurchasing,
  isSignedIn,
  onBuy,
}: ProductCardProps) {
  return (
    <Card>
      <CardContent className="px-4 py-4">
        <div className="flex flex-col gap-4 sm:flex-row sm:items-center">
          <div
            aria-hidden="true"
            className="grid size-20 shrink-0 place-items-center rounded-xl bg-muted text-muted-foreground"
          >
            <PackageOpen className="size-8" />
            <span className="sr-only">Product image placeholder</span>
          </div>

          <div className="min-w-0 flex-1 space-y-3">
            <div className="flex flex-wrap items-start justify-between gap-2">
              <div>
                <h2 className="text-base font-semibold leading-none">{product.name}</h2>
                <CardDescription className="mt-1">
                  Lifespan: {product.lifespanCups} cups.
                </CardDescription>
              </div>
              <span className="rounded-full bg-secondary px-2.5 py-1 text-xs font-medium text-secondary-foreground">
                {formatLabel(product.category)}
              </span>
            </div>

            {product.brews.length > 0 ? (
              <p className="text-sm text-muted-foreground">
                Brews: {product.brews.map(formatLabel).join(', ')}
              </p>
            ) : null}

            <div>
              <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
                Effects and modifiers
              </p>
              <ul className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-sm">
                {product.effects.length > 0 ? (
                  product.effects.map((effect) => (
                    <li key={effect.id}>{describeEffect(effect)}</li>
                  ))
                ) : (
                  <li className="text-muted-foreground">No effects</li>
                )}
              </ul>
            </div>
          </div>

          <div className="flex shrink-0 flex-row items-center justify-between gap-3 border-t border-border pt-3 sm:flex-col sm:items-end sm:border-t-0 sm:pt-0">
            <p className="font-mono text-lg font-semibold tabular-nums">
              {formatPrice(product.price)}
            </p>
            <Button
              type="button"
              disabled={!isSignedIn || isPurchaseInProgress}
              aria-label={`Buy ${product.name} for ${formatPrice(product.price)}`}
              onClick={() => onBuy(product)}
            >
              {isPurchasing ? 'Buying...' : 'Buy'}
            </Button>
          </div>
        </div>
      </CardContent>
    </Card>
  )
}

export function MarketScreen({ user }: ScreenProps) {
  const { products, isLoading, loadError, purchasingProductId, reload, buy } = useMarket(
    user?.id ?? null,
  )

  return (
    <section aria-labelledby="market-title" className="grid gap-6">
      <header className="grid gap-1">
        <h1 id="market-title" className="text-xl font-semibold">
          Market
        </h1>
        <p className="text-sm text-muted-foreground">
          Browse cafe supplies and equipment.
        </p>
      </header>

      {isLoading ? (
        <div
          role="status"
          aria-busy="true"
          className="py-12 text-center text-sm text-muted-foreground"
        >
          Loading products...
        </div>
      ) : loadError !== null && products.length === 0 ? (
        <div
          role="alert"
          className="grid justify-items-center gap-3 rounded-xl border border-border bg-card p-8 text-center"
        >
          <p className="text-sm text-muted-foreground">{loadError}</p>
          <Button type="button" variant="outline" onClick={() => void reload()}>
            Try again
          </Button>
        </div>
      ) : products.length === 0 ? (
        <p className="rounded-xl border border-border bg-card p-8 text-center text-sm text-muted-foreground">
          No products are available.
        </p>
      ) : (
        <ul aria-label="Market products" className="grid gap-3">
          {products.map((product) => (
            <li key={product.id}>
              <ProductCard
                product={product}
                isPurchaseInProgress={purchasingProductId !== null}
                isPurchasing={purchasingProductId === product.id}
                isSignedIn={user !== null}
                onBuy={(selectedProduct) => void buy(selectedProduct)}
              />
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
