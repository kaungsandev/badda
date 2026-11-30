import { useState } from 'react'
import { Briefcase } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/Card'
import { CafeScreen } from '@/features/cafe'
import type { ScreenProps } from '@/types/navigation'

/**
 * Home screen.
 *
 * It holds one widget for now: the part-time work entry, which starts a shift
 * and opens the cafe in place of the Home content. The shift lives in the Rust
 * core and is owned by the signed-in account, so returning here does not end a
 * running shift; reopening shows it again.
 */
export function HomeScreen({ user }: ScreenProps) {
  const [isCafeOpen, setIsCafeOpen] = useState(false)

  if (isCafeOpen && user !== null) {
    return (
      <CafeScreen
        userId={user.id}
        onExit={() => {
          setIsCafeOpen(false)
        }}
      />
    )
  }

  return (
    <section aria-label="Home" className="grid gap-6">
      <h1 className="text-xl font-semibold">Home</h1>

      <Card className="max-w-md">
        <CardHeader>
          <CardTitle className="flex items-center gap-2 text-base">
            <Briefcase aria-hidden="true" />
            Part-Time Work
          </CardTitle>
          <CardDescription>Cafe — a 10 min shift, 25 cups target.</CardDescription>
        </CardHeader>
        <CardContent>
          <Button
            type="button"
            disabled={user === null}
            onClick={() => {
              setIsCafeOpen(true)
            }}
          >
            Take Job
          </Button>
        </CardContent>
      </Card>
    </section>
  )
}
