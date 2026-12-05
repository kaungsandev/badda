import { useEffect, useState } from 'react'
import { X } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import { cn } from '@/lib/utils'

import { useBlackjack } from '../hooks/useBlackjack'
import {
  describeBlackjackOutcome,
  describeBlackjackStatus,
  formatAmount,
  formatNet,
} from '../lib/format'
import { toStake } from '../model/bets'
import type { BlackjackHand, BlackjackRound } from '../model/types'
import { PlayingCard } from './PlayingCard'

type BlackjackGameDialogProps = {
  readonly userId: string
  readonly onClose: () => void
}

type PlayerHandProps = {
  readonly hand: BlackjackHand
  readonly index: number
  readonly count: number
  readonly isActive: boolean
}

/** One player hand, its cards, total and stake. */
function PlayerHand({ hand, index, count, isActive }: PlayerHandProps) {
  const outcome = hand.outcome === null ? null : describeBlackjackOutcome(hand.outcome)
  const label = outcome ?? describeBlackjackStatus(hand.status)
  const won = hand.outcome === 'win' || hand.outcome === 'blackjack'

  return (
    <div
      className={cn(
        'grid gap-3 rounded-xl border p-3',
        isActive ? 'border-ring bg-background ring-2 ring-ring/30' : 'border-border bg-muted/40',
      )}
    >
      <div className="flex items-center justify-between gap-2 text-xs">
        <span className="font-semibold uppercase tracking-wide text-muted-foreground">
          Hand {index + 1} of {count}
        </span>
        <span
          className={cn(
            'rounded-full px-2 py-0.5 font-medium',
            won
              ? 'bg-primary text-primary-foreground'
              : hand.outcome === 'lose'
                ? 'bg-muted text-muted-foreground'
                : 'bg-secondary text-secondary-foreground',
          )}
        >
          {label}
        </span>
      </div>

      <div className="flex flex-wrap gap-2">
        {hand.cards.map((card, cardIndex) => (
          <PlayingCard key={`${card.rank}-${card.suit}-${cardIndex}`} card={card} />
        ))}
      </div>

      <p className="text-sm">
        Total <span className="font-mono font-semibold tabular-nums">{hand.total}</span>
        {hand.soft ? ' (soft)' : ''}
        <span className="text-muted-foreground"> · {formatAmount(hand.bet)} staked</span>
        {hand.isDoubled ? <span className="text-muted-foreground"> · doubled</span> : null}
      </p>
    </div>
  )
}

/** The dealer's row; the hole card stays face down until the round ends. */
function DealerHand({ round }: { readonly round: BlackjackRound }) {
  return (
    <div className="grid gap-3 rounded-xl border border-border bg-muted/40 p-3">
      <div className="flex items-center justify-between gap-2 text-xs">
        <span className="font-semibold uppercase tracking-wide text-muted-foreground">Dealer</span>
        <span className="font-medium text-muted-foreground">
          {round.dealer.hidden ? `Showing ${round.dealer.total}` : `Total ${round.dealer.total}`}
        </span>
      </div>

      <div className="flex flex-wrap gap-2">
        {round.dealer.cards.map((card, cardIndex) => (
          <PlayingCard key={`${card.rank}-${card.suit}-${cardIndex}`} card={card} />
        ))}
        {round.dealer.hidden ? <PlayingCard faceDown /> : null}
      </div>
    </div>
  )
}

/** Staked, returned and net of a finished round. */
function RoundSummary({ round }: { readonly round: BlackjackRound }) {
  return (
    <div className="mt-4 rounded-xl border border-border bg-muted/60 p-4 text-sm">
      <p className="font-medium">Round finished</p>
      <dl className="mt-2 grid grid-cols-3 gap-2 text-xs text-muted-foreground">
        <div>
          <dt>Staked</dt>
          <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
            {formatAmount(round.bet)}
          </dd>
        </div>
        <div>
          <dt>Returned</dt>
          <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
            {formatAmount(round.payout)}
          </dd>
        </div>
        <div>
          <dt>Net</dt>
          <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
            {formatNet(round.net)}
          </dd>
        </div>
      </dl>
    </div>
  )
}

/**
 * The blackjack popup. It asks the hook for the table and sends only the chosen
 * intent. The core owns the deck, totals, outcomes and money; the popup renders
 * the returned DTO and the actions the core says are available.
 */
export function BlackjackGameDialog({ userId, onClose }: BlackjackGameDialogProps) {
  const { table, isLoading, isBusy, error, deal, hit, stand, double, split } = useBlackjack(userId)
  const [betInput, setBetInput] = useState('')

  const bet = toStake(betInput)
  const isPlayerTurn = table?.phase === 'player'
  const activeHand = table?.activeHand ?? null
  const canDeal =
    table !== null &&
    !isPlayerTurn &&
    !isBusy &&
    !isLoading &&
    bet > 0 &&
    bet <= table.balance

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === 'Escape' && !isBusy) {
        onClose()
      }
    }

    window.addEventListener('keydown', handleKeyDown)

    return () => {
      window.removeEventListener('keydown', handleKeyDown)
    }
  }, [isBusy, onClose])

  async function handleDeal() {
    if (!canDeal) {
      return
    }

    if (await deal(bet)) {
      setBetInput('')
    }
  }

  const status = isLoading
    ? 'Loading the table...'
    : isPlayerTurn
      ? `Your turn${activeHand === null ? '' : ` — hand ${activeHand + 1}`}.`
      : table?.phase === 'finished'
        ? 'The round is finished. Place a new bet to deal again.'
        : 'Place your bet to deal.'

  return (
    <div
      role="presentation"
      className="fixed inset-0 z-50 overflow-y-auto bg-ink-950/60 p-4 backdrop-blur-sm"
      onClick={(event) => {
        if (event.target === event.currentTarget && !isBusy) {
          onClose()
        }
      }}
    >
      <div className="flex min-h-full items-center justify-center">
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="blackjack-game-title"
          className="w-full max-w-2xl rounded-2xl border border-border bg-card p-5 text-card-foreground shadow-lg"
        >
          <header className="flex items-start justify-between gap-3">
            <div>
              <h2 id="blackjack-game-title" className="text-lg font-semibold">
                Blackjack
              </h2>
              <p className="mt-1 text-sm text-muted-foreground">
                Beat the dealer without going over 21. A natural pays 3:2; the dealer stands on
                every 17.
              </p>
            </div>
            <Button
              type="button"
              variant="ghost"
              size="icon"
              disabled={isBusy}
              aria-label="Close blackjack game"
              onClick={onClose}
            >
              <X aria-hidden="true" />
            </Button>
          </header>

          {isLoading ? (
            <p className="mt-5 text-sm text-muted-foreground">Loading the table...</p>
          ) : table === null ? (
            <p className="mt-5 text-sm text-muted-foreground">
              The table could not be read. Close and reopen the game to try again.
            </p>
          ) : (
            <>
              {table.hands.length > 0 ? (
                <>
                  <div className="mt-5">
                    <DealerHand round={table} />
                  </div>

                  <div className="mt-3 grid gap-3 sm:grid-cols-2">
                    {table.hands.map((hand, index) => (
                      <PlayerHand
                        key={index}
                        hand={hand}
                        index={index}
                        count={table.hands.length}
                        isActive={table.phase === 'player' && table.activeHand === index}
                      />
                    ))}
                  </div>
                </>
              ) : null}

              <p aria-live="polite" className="mt-3 text-sm text-muted-foreground">
                {status}
                <span className="text-foreground">
                  {' '}
                  Wallet:{' '}
                  <span className="font-mono tabular-nums">{formatAmount(table.balance)}</span>
                </span>
              </p>

              {table.phase === 'finished' ? <RoundSummary round={table} /> : null}

              {isPlayerTurn ? (
                <div className="mt-5 grid grid-cols-2 gap-2 border-t border-border pt-4 sm:grid-cols-4">
                  <Button
                    type="button"
                    disabled={!table.actions.hit || isBusy}
                    onClick={() => void hit()}
                  >
                    Hit
                  </Button>
                  <Button
                    type="button"
                    variant="outline"
                    disabled={!table.actions.stand || isBusy}
                    onClick={() => void stand()}
                  >
                    Stand
                  </Button>
                  <Button
                    type="button"
                    variant="outline"
                    disabled={!table.actions.double || isBusy}
                    onClick={() => void double()}
                  >
                    Double
                  </Button>
                  <Button
                    type="button"
                    variant="outline"
                    disabled={!table.actions.split || isBusy}
                    onClick={() => void split()}
                  >
                    Split
                  </Button>
                </div>
              ) : (
                <div className="mt-5 flex flex-wrap items-end justify-between gap-3 border-t border-border pt-4">
                  <label className="grid gap-1 text-sm">
                    <span className="font-medium">Bet</span>
                    <Input
                      type="number"
                      inputMode="numeric"
                      min={1}
                      step={1}
                      placeholder="0"
                      value={betInput}
                      disabled={isBusy}
                      className="w-40 font-mono tabular-nums"
                      onChange={(event) => setBetInput(event.target.value)}
                    />
                    <span className="text-xs text-muted-foreground">
                      Whole Kyats, up to your wallet.
                    </span>
                  </label>

                  <div className="flex items-center gap-2">
                    <Button type="button" variant="outline" disabled={isBusy} onClick={onClose}>
                      Close
                    </Button>
                    <Button type="button" disabled={!canDeal} onClick={() => void handleDeal()}>
                      {isBusy ? 'Dealing...' : 'Deal'}
                    </Button>
                  </div>
                </div>
              )}
            </>
          )}

          {error !== null ? (
            <p role="alert" className="mt-3 text-sm text-destructive">
              {error}
            </p>
          ) : null}

          <p className="mt-3 text-xs text-muted-foreground">
            An unfinished hand is kept while the app runs. Closing the app forfeits the stake
            already taken; a natural pays 3:2 and a push returns the stake.
          </p>
        </div>
      </div>
    </div>
  )
}
