# Feature — `za` (UI)

## Responsibility

Lists chance games and hosts their popup UI: Dice (ADR 0024) and Blackjack
(ADR 0026). The feature never computes money, card values or dice values: the
core owns the deck, the totals, the outcomes and the payouts. The UI sends the
bet or the chosen action and renders the returned DTO.

## Current state

The screen lists two game cards. Dice shows the three multipliers and opens a
popup with two dice, three whole-unit amount boxes (below 7, exactly 7, above
7), the running total stake and one roll button. A roll animates the dice the
core returned, then shows the total, outcome, stake, returned amount and the
wallet balance after the round. The boxes clear after every resolved round, win
or lose. Closing the dice popup discards the round.

Blackjack opens a table with the dealer row, one row per player hand, the
wallet balance, the active hand, and the actions the core reports (Hit, Stand,
Double, Split). When no hand is active, a whole-Kyat bet box and a Deal button
replace the action row. A finished round shows the dealer's full hand, each
hand's outcome, the total staked, the returned amount and the net. Closing and
reopening the popup asks the core for the current round, so an active hand is
not lost; an unfinished hand is forfeited only if the application process ends.

The wallet balance shown in the sidebar updates from `wallet:balance_changed`
after every committed debit or credit.

## Public surface

`index.ts` exports `ZaScreen` for the application route.

## Commands and events

The commands live in the Rust core (see
`src-tauri/src/features/za/README.md`). `api/client.ts` wraps them through
`src/lib/ipc`; it is the only file in this feature that calls `invoke`.

| Kind | Id | Payload | Result |
| --- | --- | --- | --- |
| command | `za.play_dice` | `{ request: { userId, above, below, equal } }` | `{ ok: true, data: DiceResultDto }` |
| command | `za.deal_blackjack` | `{ request: { userId, bet } }` | `{ ok: true, data: BlackjackStateDto }` |
| command | `za.get_blackjack_state` | `{ request: { userId } }` | `{ ok: true, data: BlackjackStateDto }` |
| command | `za.hit_blackjack` | `{ request: { userId } }` | `{ ok: true, data: BlackjackStateDto }` |
| command | `za.stand_blackjack` | `{ request: { userId } }` | `{ ok: true, data: BlackjackStateDto }` |
| command | `za.double_blackjack` | `{ request: { userId } }` | `{ ok: true, data: BlackjackStateDto }` |
| command | `za.split_blackjack` | `{ request: { userId } }` | `{ ok: true, data: BlackjackStateDto }` |
| event | — | none | — |

The feature subscribes to no event. A successful debit or credit emits
`wallet:balance_changed` from the wallet feature, which the sidebar listens to.

## DTO mirror

`api/types.ts` mirrors the Rust DTOs field-for-field (ADR 0003, ADR 0026):

| Type | Rust source |
| --- | --- |
| `DiceBetRequest` | `DiceBetRequestDto` in `dto/play_dice_dto.rs` |
| `DiceResult` | `DiceResultDto` in `dto/play_dice_dto.rs` |
| `DealBlackjackRequest` | `DealBlackjackRequestDto` in `dto/blackjack_dto.rs` |
| `BlackjackRequest` | `BlackjackRequestDto` in `dto/blackjack_dto.rs` |
| `BlackjackState` | `BlackjackStateDto` in `dto/blackjack_dto.rs` |

The nested blackjack types mirror `BlackjackHandDto`, `BlackjackDealerDto`,
`BlackjackCardDto` and `BlackjackActionsDto`. `outcome`, `status`, `phase`,
`rank` and `suit` travel as their stable strings.

## Error codes

| Code | Meaning |
| --- | --- |
| `wallet.insufficient_funds` | The stake is larger than the wallet; no money moved |
| `za.invalid_bet` | The blackjack bet is not above zero |
| `za.hand_in_progress` | A blackjack round must be finished before dealing again |
| `za.no_active_hand` | There is no hand to act on |
| `za.action_not_allowed` | The core does not allow that action for the active hand |
| `za.deck_exhausted` | The round ran out of cards |
| `core.storage_unavailable` | A wallet read or write fails |

A dice round with no stake in any box is rejected by the core before the roll.

## Owned state

The open popup, the bet box and the returned table live in the
`components`/`hooks` pair. The active blackjack round is owned by the Rust core
and survives closing the popup while the application runs. The wallet balance is
owned by the `wallet` feature.

## Layers

| Layer | Files |
| --- | --- |
| `components/` | `ZaScreen.tsx` (game list), `DiceGameDialog.tsx` and `BlackjackGameDialog.tsx` (popups), `Die.tsx` and `PlayingCard.tsx` (faces) |
| `hooks/` | `useZaDice.ts` (dice round), `useBlackjack.ts` (table load, actions and pending state) |
| `api/` | `types.ts` (DTO mirror), `client.ts` (typed command wrappers) |
| `model/` | `types.ts` (dice, blackjack, game and odds types), `bets.ts` (stake reading and dice labels) |
| `lib/` | `format.ts` (amounts, net and outcome labels), `delay.ts` (minimum roll animation), `failure.ts` (failure messages) |
| `index.ts` | exports `ZaScreen` |

## Not implemented

- More games, bet history, persistent rounds, insurance, surrender, even money,
  a multi-deck shoe and stake limits beyond the wallet balance.
- No tests.
