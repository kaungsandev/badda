import { useState, type ReactNode } from 'react'
import { Dices, House, Landmark, LogOut, PanelLeftClose, PanelLeftOpen, Store } from 'lucide-react'

import { Avatar } from '@/components/ui/Avatar'
import { Button } from '@/components/ui/Button'
import { WalletBalance } from '@/features/wallet'
import type { AppRouteId } from '@/types/navigation'
import type { SignedInUser } from '@/types/session'

type AppShellProps = {
  readonly user: SignedInUser | null
  readonly currentRoute: AppRouteId
  readonly onNavigate: (route: AppRouteId) => void
  readonly children: ReactNode
}

/**
 * Application chrome for screens that need navigation: a collapsible
 * sidebar on the left, a toggle in the content header, and the screen in the
 * remaining area. It knows route ids, not screens. It is fixed to the window,
 * and the sidebar and content area each scroll vertically on their own;
 * scrolling never chains to the window.
 *
 * The sidebar shows the signed-in player above a divider, then the navigation
 * links. Icons come from `lucide-react` (ADR 0008) and inherit the text colour.
 */
export function AppShell({ user, currentRoute, onNavigate, children }: AppShellProps) {
  const [isSidebarVisible, setIsSidebarVisible] = useState(true)

  return (
    <div className="fixed inset-0 flex overflow-clip bg-background text-foreground">
      {isSidebarVisible ? (
        <aside className="flex w-60 shrink-0 flex-col overflow-y-auto overscroll-contain border-r border-sidebar-border bg-sidebar text-sidebar-foreground">
          {user ? (
            <>
              <div className="flex items-center gap-3 px-3 py-3">
                <Avatar name={user.username} className="size-10" />
                <span className="min-w-0 flex-1 truncate text-sm font-medium">{user.username}</span>
              </div>
              <WalletBalance userId={user.id} />
              <hr className="border-sidebar-border" />
            </>
          ) : null}

          <nav aria-label="Main" className="flex flex-1 flex-col gap-1 p-2">
            <Button
              variant={currentRoute === 'home' ? 'secondary' : 'ghost'}
              className="justify-start"
              aria-current={currentRoute === 'home' ? 'page' : undefined}
              onClick={() => onNavigate('home')}
            >
              <House aria-hidden="true" />
              Home
            </Button>
            <Button
              variant={currentRoute === 'bank' ? 'secondary' : 'ghost'}
              className="justify-start"
              aria-current={currentRoute === 'bank' ? 'page' : undefined}
              onClick={() => onNavigate('bank')}
            >
              <Landmark aria-hidden="true" />
              Bank
            </Button>
            <Button
              variant={currentRoute === 'market' ? 'secondary' : 'ghost'}
              className="justify-start"
              aria-current={currentRoute === 'market' ? 'page' : undefined}
              onClick={() => onNavigate('market')}
            >
              <Store aria-hidden="true" />
              Market
            </Button>
            <Button
              variant={currentRoute === 'za' ? 'secondary' : 'ghost'}
              className="justify-start"
              aria-current={currentRoute === 'za' ? 'page' : undefined}
              onClick={() => onNavigate('za')}
            >
              <Dices aria-hidden="true" />
              Za
            </Button>
          </nav>

          <div className="border-t border-sidebar-border p-2">
            <Button
              variant="outline"
              className="w-full justify-start"
              onClick={() => onNavigate('auth')}
            >
              <LogOut aria-hidden="true" />
              Exit
            </Button>
          </div>
        </aside>
      ) : null}

      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <header className="flex h-14 shrink-0 items-center border-b border-border px-4">
          <Button
            variant="ghost"
            size="icon"
            aria-expanded={isSidebarVisible}
            aria-label={isSidebarVisible ? 'Hide sidebar' : 'Show sidebar'}
            onClick={() => setIsSidebarVisible((visible) => !visible)}
          >
            {isSidebarVisible ? (
              <PanelLeftClose aria-hidden="true" />
            ) : (
              <PanelLeftOpen aria-hidden="true" />
            )}
          </Button>
        </header>
        <main className="min-h-0 flex-1 overflow-y-auto overscroll-contain p-6">{children}</main>
      </div>
    </div>
  )
}
