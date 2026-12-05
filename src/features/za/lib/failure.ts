import { IpcError } from '@/lib/ipc'

/**
 * Turns a gateway rejection into the message shown inside a game popup.
 *
 * The core owns the player-facing text; the only rewrite is the wallet's
 * purchase wording, which would otherwise describe a bet as a purchase.
 */
export function describeRollFailure(failure: unknown): string {
  return describeBetFailure(failure, 'You cannot stake more than your wallet holds.')
}

/** Same mapping for the blackjack table's bets, doubles and splits. */
export function describeBlackjackFailure(failure: unknown): string {
  return describeBetFailure(failure, 'You cannot stake more than your wallet holds.')
}

function describeBetFailure(failure: unknown, insufficientFunds: string): string {
  if (failure instanceof IpcError) {
    if (failure.code === 'wallet.insufficient_funds') {
      return insufficientFunds
    }

    return failure.message
  }

  if (failure instanceof Error) {
    return failure.message
  }

  return String(failure)
}
