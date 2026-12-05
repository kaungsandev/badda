import { useState, type ComponentType } from 'react'

import { AuthScreen } from '@/features/auth'
import { BankScreen } from '@/features/bank'
import { HomeScreen } from '@/features/home'
import { MarketScreen } from '@/features/market'
import { ZaScreen } from '@/features/za'
import type { AppRouteId, ScreenProps } from '@/types/navigation'

/**
 * Screen registry. `app/` is the only place that knows which features exist;
 * each entry points at a feature's public surface, never at its internals.
 *
 * `chrome` decides what wraps the screen: `bare` renders the screen on its
 * own, `shell` renders it inside `app/shell/AppShell`.
 */
export type AppChrome = 'bare' | 'shell'

export type AppRoute = {
  readonly id: AppRouteId
  readonly chrome: AppChrome
  readonly Component: ComponentType<ScreenProps>
}

export const routes: readonly AppRoute[] = [
  { id: 'auth', chrome: 'bare', Component: AuthScreen },
  { id: 'home', chrome: 'shell', Component: HomeScreen },
  { id: 'bank', chrome: 'shell', Component: BankScreen },
  { id: 'market', chrome: 'shell', Component: MarketScreen },
  { id: 'za', chrome: 'shell', Component: ZaScreen },
]

export const DEFAULT_ROUTE_ID: AppRouteId = 'auth'

const FALLBACK_ROUTE: AppRoute = routes[0]

export type AppRouteState = {
  readonly route: AppRoute
  readonly navigate: (route: AppRouteId) => void
}

/**
 * Current route state. Deliberately not a routing library: the registry above
 * is the whole vocabulary, and screens only receive `navigate` (see
 * `src/types/navigation.ts`), so no screen imports the registry itself.
 */
export function useAppRoute(): AppRouteState {
  const [routeId, setRouteId] = useState<AppRouteId>(DEFAULT_ROUTE_ID)

  return {
    route: routes.find((route) => route.id === routeId) ?? FALLBACK_ROUTE,
    navigate: (nextRoute: AppRouteId) => setRouteId(nextRoute),
  }
}
