import type { DiceBet, DiceOutcome } from './types'

/**
 * Reads a bet box as a whole, non-negative amount. An empty or malformed box
 * contributes `0`; the core still validates the total.
 */
export function toStake(value: string): number {
  const parsed = Number(value)

  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return 0
  }

  return parsed
}

/** The sum of the three boxes. */
export function totalStake(bet: DiceBet): number {
  return bet.above + bet.below + bet.equal
}

/** Human label of the dice outcomes. */
export function describeOutcome(outcome: DiceOutcome): string {
  const labels: Record<DiceOutcome, string> = {
    above: 'Above 7',
    below: 'Below 7',
    equal: 'Exactly 7',
  }

  return labels[outcome]
}
