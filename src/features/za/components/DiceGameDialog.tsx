import { useEffect, useState } from 'react'
import { X } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'

import { useZaDice } from '../hooks/useZaDice'
import { describeOutcome, toStake, totalStake } from '../model/bets'
import { DICE_ODDS, type DiceBet, type DiceOutcome } from '../model/types'
import { describePayout, formatAmount } from '../lib/format'
import { Die } from './Die'

type DiceGameDialogProps = {
  readonly userId: string
  readonly onClose: () => void
}

type Amounts = {
  readonly above: string
  readonly below: string
  readonly equal: string
}

const EMPTY_AMOUNTS: Amounts = { above: '', below: '', equal: '' }

type BetFieldProps = {
  readonly label: string
  readonly hint: string
  readonly odds: number
  readonly value: string
  readonly disabled: boolean
  readonly onChange: (value: string) => void
}

/** One outcome box: its label, multiplier and whole-unit amount. */
function BetField({ label, hint, odds, value, disabled, onChange }: BetFieldProps) {
  return (
    <label className="grid gap-1 rounded-xl border border-border bg-background p-3">
      <span className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
        {label}
      </span>
      <span className="text-sm font-medium">{hint}</span>
      <span className="text-xs font-medium text-primary">Pays x{odds}</span>
      <Input
        type="number"
        inputMode="numeric"
        min={0}
        step={1}
        placeholder="0"
        value={value}
        disabled={disabled}
        aria-label={`Bet on ${hint.toLowerCase()}`}
        className="mt-1 font-mono tabular-nums"
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  )
}

/**
 * The dice game popup. It collects up to three whole-unit stakes, asks the
 * owning hook for one round, animates the returned dice and clears the boxes
 * so the next round can be placed. The wallet itself is owned by the wallet
 * feature; the summary repeats the balance the core returned.
 */
export function DiceGameDialog({ userId, onClose }: DiceGameDialogProps) {
  const { isRolling, result, error, roll } = useZaDice(userId)
  const [amounts, setAmounts] = useState<Amounts>(EMPTY_AMOUNTS)

  const bet: DiceBet = {
    above: toStake(amounts.above),
    below: toStake(amounts.below),
    equal: toStake(amounts.equal),
  }
  const stake = totalStake(bet)
  const canRoll = stake > 0 && !isRolling

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === 'Escape' && !isRolling) {
        onClose()
      }
    }

    window.addEventListener('keydown', handleKeyDown)

    return () => {
      window.removeEventListener('keydown', handleKeyDown)
    }
  }, [isRolling, onClose])

  async function handleRoll() {
    if (!canRoll) {
      return
    }

    const wasResolved = await roll(bet)

    if (wasResolved) {
      setAmounts(EMPTY_AMOUNTS)
    }
  }

  function updateAmount(outcome: DiceOutcome, value: string) {
    setAmounts((current) => ({ ...current, [outcome]: value }))
  }

  const status = isRolling
    ? 'Rolling the dice...'
    : result !== null
      ? `${describeOutcome(result.outcome)} — total ${result.total}.`
      : 'Place your bets, then roll.'

  return (
    <div
      role="presentation"
      className="fixed inset-0 z-50 overflow-y-auto bg-ink-950/60 p-4 backdrop-blur-sm"
      onClick={(event) => {
        if (event.target === event.currentTarget && !isRolling) {
          onClose()
        }
      }}
    >
      <div className="flex min-h-full items-center justify-center">
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="dice-game-title"
          className="w-full max-w-lg rounded-2xl border border-border bg-card p-5 text-card-foreground shadow-lg"
        >
          <header className="flex items-start justify-between gap-3">
            <div>
              <h2 id="dice-game-title" className="text-lg font-semibold">
                Dice
              </h2>
              <p className="mt-1 text-sm text-muted-foreground">
                Two dice are rolled. Bet on the total, not on how the dice land.
              </p>
            </div>
            <Button
              type="button"
              variant="ghost"
              size="icon"
              disabled={isRolling}
              aria-label="Close dice game"
              onClick={onClose}
            >
              <X aria-hidden="true" />
            </Button>
          </header>

          <div className="mt-5 flex items-center justify-center gap-6 rounded-2xl bg-muted/60 p-5">
            <Die value={result?.dieOne ?? 1} isRolling={isRolling} />
            <Die value={result?.dieTwo ?? 1} isRolling={isRolling} />
          </div>

          <p aria-live="polite" className="mt-2 text-center text-sm text-muted-foreground">
            {status}
          </p>

          <div className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
            <BetField
              label="Below"
              hint="Below 7"
              odds={DICE_ODDS.below}
              value={amounts.below}
              disabled={isRolling}
              onChange={(value) => updateAmount('below', value)}
            />
            <BetField
              label="Equal"
              hint="Exactly 7"
              odds={DICE_ODDS.equal}
              value={amounts.equal}
              disabled={isRolling}
              onChange={(value) => updateAmount('equal', value)}
            />
            <BetField
              label="Above"
              hint="Above 7"
              odds={DICE_ODDS.above}
              value={amounts.above}
              disabled={isRolling}
              onChange={(value) => updateAmount('above', value)}
            />
          </div>

          {error !== null ? (
            <p role="alert" className="mt-3 text-sm text-destructive">
              {error}
            </p>
          ) : null}

          {result !== null && !isRolling ? (
            <div className="mt-4 rounded-xl border border-border bg-muted/60 p-4 text-sm">
              <p className="font-medium">
                {describeOutcome(result.outcome)} — total {result.total}
              </p>
              <dl className="mt-2 grid grid-cols-3 gap-2 text-xs text-muted-foreground">
                <div>
                  <dt>Stake</dt>
                  <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
                    {formatAmount(result.stake)}
                  </dd>
                </div>
                <div>
                  <dt>Returned</dt>
                  <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
                    {formatAmount(result.payout)}
                  </dd>
                </div>
                <div>
                  <dt>Wallet after</dt>
                  <dd className="mt-0.5 font-mono text-sm text-foreground tabular-nums">
                    {formatAmount(result.balance)}
                  </dd>
                </div>
              </dl>
              <p className="mt-2 text-muted-foreground">{describePayout(result)}</p>
            </div>
          ) : null}

          <div className="mt-5 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4">
            <p className="text-sm">
              Total stake:{' '}
              <span className="font-mono font-semibold tabular-nums">{formatAmount(stake)}</span>
            </p>
            <div className="flex items-center gap-2">
              <Button type="button" variant="outline" disabled={isRolling} onClick={onClose}>
                Close
              </Button>
              <Button type="button" disabled={!canRoll} onClick={() => void handleRoll()}>
                {isRolling ? 'Rolling...' : 'Place bet'}
              </Button>
            </div>
          </div>

          <p className="mt-2 text-xs text-muted-foreground">
            The full stake is taken when you roll. Winning boxes return their stake plus the
            multiplier; losing boxes return nothing.
          </p>
        </div>
      </div>
    </div>
  )
}
