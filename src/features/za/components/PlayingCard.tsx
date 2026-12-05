import type { BlackjackCard as BlackjackCardValue, BlackjackSuit } from '../model/types'

const SUITS: Record<BlackjackSuit, { readonly symbol: string; readonly label: string }> = {
  clubs: { symbol: '♣', label: 'clubs' },
  diamonds: { symbol: '♦', label: 'diamonds' },
  hearts: { symbol: '♥', label: 'hearts' },
  spades: { symbol: '♠', label: 'spades' },
}

const RANK_LABELS: Record<BlackjackCardValue['rank'], string> = {
  A: 'Ace',
  '2': 'Two',
  '3': 'Three',
  '4': 'Four',
  '5': 'Five',
  '6': 'Six',
  '7': 'Seven',
  '8': 'Eight',
  '9': 'Nine',
  '10': 'Ten',
  J: 'Jack',
  Q: 'Queen',
  K: 'King',
}

type PlayingCardProps = {
  readonly card?: BlackjackCardValue
  readonly faceDown?: boolean
}

/**
 * One playing card. Presentational: the rank, suit and face-down flag come
 * from the DTO; the component never calculates a hand total.
 */
export function PlayingCard({ card, faceDown = false }: PlayingCardProps) {
  if (faceDown) {
    return (
      <div
        role="img"
        aria-label="Face-down card"
        className="grid h-28 w-20 place-items-center rounded-lg border border-border bg-muted p-1.5 shadow-sm"
      >
        <div className="grid h-full w-full place-items-center rounded border border-border/70">
          <span aria-hidden="true" className="text-2xl text-muted-foreground">
            ♠
          </span>
        </div>
      </div>
    )
  }

  if (!card) {
    return null
  }

  const suit = SUITS[card.suit]
  const rank = RANK_LABELS[card.rank]

  return (
    <div
      role="img"
      aria-label={`${rank} of ${suit.label}`}
      className="flex h-28 w-20 flex-col justify-between rounded-lg border border-border bg-background p-2 text-foreground shadow-sm"
    >
      <div className="flex items-start justify-between text-sm font-semibold leading-none">
        <span>{card.rank}</span>
        <span aria-hidden="true">{suit.symbol}</span>
      </div>
      <span aria-hidden="true" className="self-center text-3xl leading-none">
        {suit.symbol}
      </span>
      <div
        aria-hidden="true"
        className="flex rotate-180 items-start justify-between text-sm font-semibold leading-none"
      >
        <span>{card.rank}</span>
        <span>{suit.symbol}</span>
      </div>
    </div>
  )
}
