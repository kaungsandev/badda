/** Mirror of `DiceBetRequestDto` / `DiceResultDto` (ADR 0003, ADR 0024). */
export type DiceBetRequest = {
  readonly userId: string
  readonly above: number
  readonly below: number
  readonly equal: number
}

export type DiceResult = {
  readonly dieOne: number
  readonly dieTwo: number
  readonly total: number
  readonly outcome: 'above' | 'below' | 'equal'
  readonly stake: number
  readonly payout: number
  readonly balance: number
}

/** Mirror of `DealBlackjackRequestDto` / `BlackjackRequestDto` (ADR 0026). */
export type DealBlackjackRequest = {
  readonly userId: string
  readonly bet: number
}

export type BlackjackRequest = {
  readonly userId: string
}

export type BlackjackRank =
  | 'A'
  | '2'
  | '3'
  | '4'
  | '5'
  | '6'
  | '7'
  | '8'
  | '9'
  | '10'
  | 'J'
  | 'Q'
  | 'K'

export type BlackjackSuit = 'clubs' | 'diamonds' | 'hearts' | 'spades'

export type BlackjackCard = {
  readonly rank: BlackjackRank
  readonly suit: BlackjackSuit
}

export type BlackjackHandStatus =
  | 'active'
  | 'standing'
  | 'busted'
  | 'blackjack'
  | 'resolved'

export type BlackjackOutcome = 'win' | 'lose' | 'push' | 'blackjack'

export type BlackjackPhase = 'idle' | 'player' | 'finished'

export type BlackjackHand = {
  readonly cards: readonly BlackjackCard[]
  readonly total: number
  readonly soft: boolean
  readonly bet: number
  readonly isSplit: boolean
  readonly isDoubled: boolean
  readonly status: BlackjackHandStatus
  readonly outcome: BlackjackOutcome | null
  readonly payout: number
}

export type BlackjackDealer = {
  readonly cards: readonly BlackjackCard[]
  readonly total: number
  readonly hidden: boolean
}

export type BlackjackActions = {
  readonly hit: boolean
  readonly stand: boolean
  readonly double: boolean
  readonly split: boolean
}

export type BlackjackState = {
  readonly phase: BlackjackPhase
  readonly activeHand: number | null
  readonly bet: number
  readonly hands: readonly BlackjackHand[]
  readonly dealer: BlackjackDealer
  readonly actions: BlackjackActions
  readonly balance: number
  readonly payout: number
  readonly net: number
}
