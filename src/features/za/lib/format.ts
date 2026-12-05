import type {
  BlackjackHandStatus,
  BlackjackOutcome,
  DiceRoll,
} from '../model/types'

const wholeKyats = new Intl.NumberFormat('en-US')

export function formatAmount(amount: number): string {
  return `Ks ${wholeKyats.format(amount)}`
}

/** A signed net amount, relative to the stake taken for the round. */
export function formatNet(net: number): string {
  const sign = net < 0 ? '-' : '+'

  return `${sign}${formatAmount(Math.abs(net))}`
}

/** What the roll paid back, relative to the stake taken for it. */
export function describePayout(roll: DiceRoll): string {
  if (roll.payout === 0) {
    return 'No winning outcome.'
  }

  return `Returned ${formatAmount(roll.payout)}.`
}

export function describeBlackjackOutcome(outcome: BlackjackOutcome): string {
  const labels: Record<BlackjackOutcome, string> = {
    win: 'Win',
    lose: 'Loss',
    push: 'Push',
    blackjack: 'Blackjack',
  }

  return labels[outcome]
}

export function describeBlackjackStatus(status: BlackjackHandStatus): string {
  const labels: Record<BlackjackHandStatus, string> = {
    active: 'Playing',
    standing: 'Stand',
    busted: 'Bust',
    blackjack: 'Blackjack',
    resolved: 'Done',
  }

  return labels[status]
}
