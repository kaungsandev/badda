import type { SignedInUser } from './session'

/**
 * Route vocabulary shared by the composition root (`src/app/router`) and the
 * screens that ask to move between them. The registry itself lives in
 * `src/app/router/index.ts`; this file only names the destinations.
 */
export type AppRouteId = 'auth' | 'home' | 'bank' | 'market' | 'za'

/**
 * Props every screen receives from the composition root.
 *
 * `onAuthenticated` is how a screen hands a verified account back: the
 * composition root stores the projection and moves to the Home route, so a
 * screen never imports the session or the registry itself. `user` is that same
 * projection, so an authenticated screen can act for the account — the cafe
 * uses its id for a shift and the market uses it for a purchase.
 */
export type ScreenProps = {
  navigate: (route: AppRouteId) => void
  onAuthenticated: (user: SignedInUser) => void
  /** The signed-in player; `null` on the start page, before sign-in. */
  user: SignedInUser | null
}
