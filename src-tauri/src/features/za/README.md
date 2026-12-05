# Feature — `za` (Rust)

## Responsibility

`za` owns chance games: a two-dice roll (ADR 0024) and a single-player
blackjack table (ADR 0026). It owns no storage. It mutates money only through
`WalletPort` and draws randomness only through its domain `RandomSource` port.

## Commands

| Kind | Id | Request | Result | Notes |
| --- | --- | --- | --- | --- |
| command | `za.play_dice` | `{ userId, above, below, equal }` | `DiceResultDto` | Debits the total stake, rolls two dice, credits the return |
| command | `za.deal_blackjack` | `{ userId, bet }` | `BlackjackStateDto` | Debits the bet and deals a fresh round |
| command | `za.get_blackjack_state` | `{ userId }` | `BlackjackStateDto` | Current or last finished round, or the idle state |
| command | `za.hit_blackjack` | `{ userId }` | `BlackjackStateDto` | Takes one card for the active hand |
| command | `za.stand_blackjack` | `{ userId }` | `BlackjackStateDto` | Ends the active hand |
| command | `za.double_blackjack` | `{ userId }` | `BlackjackStateDto` | Doubles the stake, takes one card and stands |
| command | `za.split_blackjack` | `{ userId }` | `BlackjackStateDto` | Splits the active same-rank pair into two hands |

## Events

None. The wallet emits `wallet:balance_changed` after a committed debit or
credit.

## Owned state

| State | Type | Mounted by |
| --- | --- | --- |
| Game service handle | `ZaHandle = Arc<ZaState>` | `app::state::mount` |

Dice is stateless. Blackjack keeps one active or finished round per account in
memory behind one mutex. No table and no file are written. A round is lost when
the application process ends; the stake debited at deal is forfeited by design.

## Dice rules

1. At least one of the three stakes must be greater than zero.
2. The total stake is debited before the dice are drawn; a stake the wallet
   cannot cover answers `wallet.insufficient_funds` and no dice are rolled.
3. The two dice are drawn from `RandomSource` as `1..=6`; the stake never
   changes the distribution.
4. The total is classified as `below` (`2..=6`), `equal` (`7`) or `above`
   (`8..=12`). Each staked box resolves independently against the same roll.
5. A winning above/below box returns `floor(stake * 195 / 100)`; a winning
   equal box returns `stake * 5`. The return includes the stake. A losing box
   returns zero.
6. A credit failure after a committed debit triggers one refund of the total
   stake through `credit`.

## Blackjack rules

1. Every deal builds a fresh 52-card deck and shuffles it with Fisher-Yates
   swaps. The swap indices come only from `RandomSource::index`.
2. The bet is a whole Kyat amount above zero; the wallet balance is the only
   cap. Deal, double and split debit through `WalletPort::spend` before the
   cards or the extra stake are applied.
3. Hit, Stand, Double and Split are available only when the core reports the
   action for the active hand. Double takes exactly one card and then stands.
4. Split is available on two cards of the same rank, up to four hands. A split
   pair of aces takes one card per hand and is resolved without further action;
   a split hand is never a natural. Re-splitting a non-ace pair is allowed up to
   the four-hand limit.
5. A natural is an initial two-card total of 21 on a hand not created by a
   split. It returns `floor(bet * 5 / 2)`, stake included. A regular win
   returns `bet * 2`, a push returns `bet`, and a loss returns `0`.
6. The dealer stands on every total of 17 or more, including soft 17. On an Ace
   or ten-value up card the dealer peeks before the player acts; a dealer
   natural ends the round immediately and a player natural pushes against it.
   The hole card is absent from the DTO until the round finishes.
7. A finished round stays in memory until the next deal replaces it. Settlement
   credits the total return once through `credit`; a credit that fails is kept
   in memory and retried at the start of the next blackjack command.

## Layers

- `commands/` — one file per command; unwrap the request, call the state
  handle, map the envelope. No rules.
- `dto/` — `DiceBetRequestDto`, `DiceResultDto`, `DealBlackjackRequestDto`,
  `BlackjackRequestDto` and the `Blackjack*Dto` response types (camelCase wire
  names).
- `service/` — dice stake and refund flow; blackjack round map, wallet debits,
  settlement retry and per-account lookup.
- `domain/` — bet and outcome values, payout math, deck building and shuffling,
  hand totals, dealer play, split/double rules and the `RandomSource` trait.
- `infrastructure/` — `ThreadRandomSource` over `rand`'s thread-local generator.

## Not implemented

- Other games, bet history, persistent rounds, insurance, surrender, even
  money, a multi-deck shoe and limits beyond the wallet balance.
- No tests.
