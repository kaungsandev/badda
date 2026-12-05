import { useCallback, useState } from 'react'
import { Dices, Spade } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Card, CardContent } from '@/components/ui/Card'
import type { ScreenProps } from '@/types/navigation'

import { BlackjackGameDialog } from './BlackjackGameDialog'
import { DiceGameDialog } from './DiceGameDialog'
import { BLACKJACK_GAME, DICE_GAME, DICE_ODDS } from '../model/types'

/**
 * The `za` game list. One card per game; opening a card mounts that game's
 * popup. The screen owns only which popup is open, never money or randomness.
 */
export function ZaScreen({ user }: ScreenProps) {
  const [isDiceOpen, setIsDiceOpen] = useState(false)
  const [isBlackjackOpen, setIsBlackjackOpen] = useState(false)
  const closeDice = useCallback(() => setIsDiceOpen(false), [])
  const closeBlackjack = useCallback(() => setIsBlackjackOpen(false), [])

  return (
    <section aria-labelledby="za-title" className="grid gap-6">
      <header className="grid gap-1">
        <h1 id="za-title" className="text-xl font-semibold">
          Za
        </h1>
        <p className="text-sm text-muted-foreground">
          Games of chance. Stake whole Kyats and play your luck.
        </p>
      </header>

      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        <Card>
          <CardContent className="grid gap-4 px-4 py-4">
            <div className="flex items-start gap-3">
              <div
                aria-hidden="true"
                className="grid size-14 shrink-0 place-items-center rounded-xl bg-primary text-primary-foreground"
              >
                <Dices className="size-7" />
              </div>
              <div className="min-w-0">
                <h2 className="text-base font-semibold leading-none">{DICE_GAME.name}</h2>
                <p className="mt-2 text-sm text-muted-foreground">{DICE_GAME.description}</p>
              </div>
            </div>

            <ul className="flex flex-wrap gap-2 text-xs">
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Below 7 · x{DICE_ODDS.below}
              </li>
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Exactly 7 · x{DICE_ODDS.equal}
              </li>
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Above 7 · x{DICE_ODDS.above}
              </li>
            </ul>

            <Button
              type="button"
              className="justify-self-start"
              disabled={user === null}
              onClick={() => setIsDiceOpen(true)}
            >
              Play dice
            </Button>
          </CardContent>
        </Card>

        <Card>
          <CardContent className="grid gap-4 px-4 py-4">
            <div className="flex items-start gap-3">
              <div
                aria-hidden="true"
                className="grid size-14 shrink-0 place-items-center rounded-xl bg-primary text-primary-foreground"
              >
                <Spade className="size-7" />
              </div>
              <div className="min-w-0">
                <h2 className="text-base font-semibold leading-none">{BLACKJACK_GAME.name}</h2>
                <p className="mt-2 text-sm text-muted-foreground">{BLACKJACK_GAME.description}</p>
              </div>
            </div>

            <ul className="flex flex-wrap gap-2 text-xs">
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Natural · 3:2
              </li>
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Dealer stands on 17
              </li>
              <li className="rounded-full bg-secondary px-2.5 py-1 font-medium text-secondary-foreground">
                Split &amp; double
              </li>
            </ul>

            <Button
              type="button"
              className="justify-self-start"
              disabled={user === null}
              onClick={() => setIsBlackjackOpen(true)}
            >
              Play blackjack
            </Button>
          </CardContent>
        </Card>
      </div>

      {isDiceOpen && user !== null ? <DiceGameDialog userId={user.id} onClose={closeDice} /> : null}

      {isBlackjackOpen && user !== null ? (
        <BlackjackGameDialog userId={user.id} onClose={closeBlackjack} />
      ) : null}
    </section>
  )
}
