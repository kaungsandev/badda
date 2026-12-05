/** Which side of 7 the two-dice total landed on (ADR 0024). */
export type DiceOutcome = 'above' | 'below' | 'equal'

/** One whole-unit stake per outcome box. */
export type DiceBet = {
  readonly above: number
  readonly below: number
  readonly equal: number
}

/** A resolved dice round mapped from `DiceResultDto`. */
export type DiceRoll = {
  readonly dieOne: number
  readonly dieTwo: number
  readonly total: number
  readonly outcome: DiceOutcome
  readonly stake: number
  readonly payout: number
  readonly balance: number
}

/** Display data of one game offered by this feature. */
export type ZaGame = {
  readonly id: string
  readonly name: string
  readonly description: string
}

export const DICE_GAME: ZaGame = {
  id: 'dice',
  name: 'Dice',
  description: 'Roll two dice and bet on the total: below 7, exactly 7, or above 7.',
}

/** Payout multipliers, stake included (ADR 0024). */
export const DICE_ODDS = {
  above: 1.95,
  below: 1.95,
  equal: 5,
} as const

/** Stable card ranks used by the blackjack table (ADR 0026). */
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

/** Stable card suits used by the blackjack table. */
export type BlackjackSuit = 'clubs' | 'diamonds' | 'hearts' | 'spades'

/** One card as returned by the core. */
export type BlackjackCard = {
  readonly rank: BlackjackRank
  readonly suit: BlackjackSuit
}

/** What the player may still do with one hand. */
export type BlackjackHandStatus =
  | 'active'
  | 'standing'
  | 'busted'
  | 'blackjack'
  | 'resolved'

/** A settled hand's result against the dealer. */
export type BlackjackOutcome = 'win' | 'lose' | 'push' | 'blackjack'

/** The two states of a round plus the no-round state. */
export type BlackjackPhase = 'idle' | 'player' | 'finished'

/** One player hand with its own stake and play state. */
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

/** The dealer's visible hand; the hole card is absent while `hidden` is true. */
export type BlackjackDealer = {
  readonly cards: readonly BlackjackCard[]
  readonly total: number
  readonly hidden: boolean
}

/** Which actions the core currently allows on the active hand. */
export type BlackjackActions = {
  readonly hit: boolean
  readonly stand: boolean
  readonly double: boolean
  readonly split: boolean
}

/** A blackjack round mapped from `BlackjackStateDto`. */
export type BlackjackRound = {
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

export const BLACKJACK_GAME: ZaGame = {
  id: 'blackjack',
  name: 'Blackjack',
  description: 'Play one hand against the dealer. Hit, stand, double or split.',
}
