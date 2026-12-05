# ADR 0026 — Za blackjack game

- **Status:** accepted
- **Date:** 2026-12-05
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

`za` owns chance games (ADR 0024). Its first game is a two-dice roll with no
state. The User asked for a second game, blackjack, played by one player against
the dealer. Unlike dice, blackjack is a multi-step hand: the player acts on one
or more hands, the dealer reacts, and money settles at the end.

Money is owned by the wallet (ADR 0015, ADR 0016, amended by ADR 0022 and
ADR 0024) and is reached only through `WalletPort`. Randomness is reached only
through the feature's `RandomSource` port (ADR 0013). The game must not add a
persistence surface, a background timer or a second money owner.

The User selected the rules: Hit, Stand, Double and Split; a natural pays 3:2;
the dealer stands on all 17; a fresh 52-card deck per hand; an in-memory hand
whose stake is forfeited when the application closes; any whole Kyat above zero
up to the wallet; same-rank splits; split aces take one card each and are then
resolved; double after split is allowed; the dealer peeks on an Ace or
ten-value up card; at most four hands; split aces may not be re-split.

## Decision

1. Add blackjack to the existing backend and UI `za` feature. It adds no table,
   no file and no background task. One active or finished round per account is
   held in memory in the backend `za` state behind one mutex.
2. The blackjack commands are:
   - `za.deal_blackjack` with `{ userId, bet }`;
   - `za.get_blackjack_state` with `{ userId }`;
   - `za.hit_blackjack`, `za.stand_blackjack`, `za.double_blackjack` and
     `za.split_blackjack`, each with `{ userId }`.
   Every command answers `BlackjackStateDto`. The feature emits no event; the
   wallet emits `wallet:balance_changed` after a committed debit or credit.
3. Each deal builds a fresh 52-card deck and shuffles it with Fisher-Yates
   swaps produced by `RandomSource::index`. The deck is not shared between
   rounds and no card history is stored.
4. The bet is a whole Kyat amount greater than zero; the wallet balance is the
   only cap. The deal debits the bet through `WalletPort::spend`. Double and
   split debit their additional stake through the same port. A rejected debit
   leaves the round unchanged.
5. A natural is an initial two-card total of 21 on a hand not created by a
   split. A winning natural returns `floor(bet * 5 / 2)`, stake included. A
   regular win returns `bet * 2`, a push returns `bet`, and a loss returns `0`.
   All money uses integer arithmetic.
6. The dealer stands on every total of 17 or more, including soft 17. When the
   up card is an Ace or a ten-value card the dealer peeks at the hole card
   before the player acts; a dealer natural ends the round immediately, and a
   player natural pushes against it. The hole card is omitted from the DTO
   until the round is finished.
7. Split is available only on two cards of the same rank, up to four hands.
   A split pair of aces takes one card per hand and is then resolved without
   hit, double or further split; a split hand is never a natural. Double is
   available on any two-card active hand, including a hand created by a split.
   Re-splitting a non-ace pair is allowed up to the four-hand limit.
8. Double applies to any two-card active hand: the stake doubles, the hand
   takes exactly one card, then stands unless it busts.
9. An active round is keyed by account and survives closing the dialog. It is
   lost when the application process ends; the stake was already debited at
   deal. A finished round stays in memory until the next deal replaces it.
10. Settlement credits the total return once through `WalletPort::credit`. A
    failed credit is queued in memory and retried at the start of the next
    blackjack command. The Rust core computes the totals, the available
    actions, the outcome and the payout; the UI sends only the bet or the
    action and renders the DTO.
11. The contract follows the existing envelope and DTO mirror (ADR 0003). The
    Rust DTO is the source of truth and `src/features/za/api/types.ts` mirrors
    it field for field.

## Consequences

**Positive**
- Blackjack reuses the `za` feature, the wallet port and the existing
  `RandomSource` adapter without a new storage or money path.
- The full hand, dealer and settlement rules stay in the Rust core, so the UI
  cannot calculate a total or a payout.
- A dialog can be closed and reopened without losing an active hand.

**Negative**
- The active round is lost if the application process ends mid-hand; the
  already-debited stake is forfeited by design.
- Split, double, peek and multi-hand settlement make the domain and the DTO
  larger than the dice game.
- A failed settlement credit depends on a later command to retry; ending the
  process before that retry loses the credit.
- Insurance, surrender, even money, a six-deck shoe and card history are not
  implemented.

## Rules enforced

1. `za` exposes exactly these blackjack commands: `deal_blackjack`,
   `get_blackjack_state`, `hit_blackjack`, `stand_blackjack`,
   `double_blackjack`, `split_blackjack`; there is no blackjack event.
2. Blackjack code lives under `src-tauri/src/features/za/`; its `domain/`
   imports no `tauri`, SQL, filesystem or asynchronous runtime, and draws
   randomness only through `RandomSource`.
3. A deal, double or split calls `WalletPort::spend` before applying the card
   or the doubled stake; a short wallet answers `wallet.insufficient_funds`
   and leaves the round unchanged.
4. Each deal creates and shuffles a new 52-card deck; the shuffle uses
   `RandomSource::index`, not a generator API called from the domain.
5. Natural, regular, push and loss returns use the integer formulas in
   decision 5; no floating-point arithmetic exists in the payout path.
6. Split eligibility is exactly two cards of the same rank and fewer than four
   hands; split aces are resolved after one card each; a split hand is never a
   natural.
7. The dealer peeks only on an Ace or ten-value up card and stands on every
   total of 17 or more.
8. Only the Rust core computes hand totals, available actions, outcomes,
   payouts and net; the TypeScript client maps DTO fields and the UI renders
   them.
9. The dealer hole card is absent from the DTO until the round is finished.
10. A finished round remains in memory until the next deal; no blackjack state
    is written to SQLite or to a file.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Persist the active round in SQLite | The User chose in-memory state with the stake forfeited on application close; a table is outside the assigned scope. |
| Let the UI own hand state or totals | Violates D31/D33 and would let the UI compute money and randomness. |
| Six-deck shoe across rounds | The User chose a fresh shuffled 52-card deck per hand. |
| Dealer hits soft 17 | The User chose the dealer stands on all 17. |
| Natural pays 1:1 | The User chose the 3:2 natural payout. |
| Mixed 10-value splits (10-K) | The User chose same-rank splits only. |
| Re-split split aces | The User chose one card per split ace and no further action. |
| Unlimited splitting | The User chose a four-hand limit. |
| One command with an `action` field | D13 assigns one command per user intent; hit, stand, double, split and deal are distinct intents. |
| Insurance, surrender or even money | Not assigned. |
