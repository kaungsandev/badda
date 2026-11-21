import { useEffect, useState } from 'react'
import { Toaster, toast } from '@yusufceng1z/ding-react'

import type { SignedInUser } from '@/types/session'

import { useAppRoute } from './router'
import { AppShell } from './shell/AppShell'

/**
 * Composition root. Resolves the current screen from the route registry,
 * renders it — wrapped in the shell when the route asks for one — and holds
 * the signed-in player the shell displays. It holds no business rule.
 */
export function App() {
  const { route, navigate } = useAppRoute()
  const [user, setUser] = useState<SignedInUser | null>(null)
  const Screen = route.Component

  useEffect(() => {
    toast.configure({ sound: true })
  }, [])

  function handleAuthenticated(authenticated: SignedInUser): void {
    setUser(authenticated)
    navigate('home')
  }

  const screen =
    route.chrome === 'shell' ? (
      <AppShell user={user} currentRoute={route.id} onNavigate={navigate}>
        <Screen navigate={navigate} onAuthenticated={handleAuthenticated} user={user} />
      </AppShell>
    ) : (
      <Screen navigate={navigate} onAuthenticated={handleAuthenticated} user={user} />
    )

  return (
    <>
      <Toaster position="top-center" theme="system" />
      {screen}
    </>
  )
}
