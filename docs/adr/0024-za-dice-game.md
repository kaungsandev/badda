# ADR 0024 — Za dice game

- **Status:** accepted
- **Date:** 2026-12-04
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

The game needs a low-stakes chance activity that lets a player risk wallet money
without real money or real gambling services. The first game is a two-dice roll.
The outcome must be random in the dice, not weighted by the player bet or by the
system. Money is owned by the wallet (ADR 0015, ADR 0016) and randomness is
reached through a domain port (ADR 0013).

## Decision

1. Add a backend `za` feature. It owns no storage and no persistent state.
2. `za.play_dice` is the only command. The request carries `userId` and zero to
   three whole-unit stakes: `above`, `below`, `equal`. At least one stake is
   greater than zero.
3. The service validates the request, debits the total stake through
   `WalletPort::spend`, rolls two six-sided dice through a `RandomSource` port,
   then credits the total return through `WalletPort::credit`.
4. The dice outcome is the sum of the two dice compared to 7: `2..=6` is
   `below`, `7` is `equal`, `8..=12` is `above`. Each placed bet resolves
   independently against the same roll.
5. Multipliers are fixed: `above` and `below` return `floor(stake * 195 / 100)`
   (x1.95, stake included); `equal` returns `stake * 5` (x5, stake included).
   A losing bet returns `0`.
6. A credit failure after a successful debit triggers one refund of the total
   stake through `WalletPort::credit`. A refund failure is logged and the error
   is returned.
7. The UI sends the bet, animates the returned dice values, and never computes
   money or randomness.

## Consequences

**Positive**
- Dice randomness and money mutation stay in the Rust core, behind existing
  ports.
- The contract is small and leaves room for more `za` games later.

**Negative**
- Fractional payouts round down, so very small `above`/`below` stakes can return
  less than the nominal multiplier.
- The feature duplicates a small random-source port shape because the cafe
  random port is feature-local.

## Rules enforced

1. `za.play_dice` is the only `za` command.
2. The total stake is debited before the roll result is applied; a player cannot
   bet more than the wallet balance.
3. Dice values come only from `RandomSource`; no code weights the roll by bet or
   by player.
4. Payout math uses integer arithmetic: `stake * 195 / 100` for above/below,
   `stake * 5` for equal, rounded down by integer division.
5. The UI does not call wallet commands to place a bet and does not generate
   dice values.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Resolve dice in the UI | Conflicts with D31/D33: randomness and wallet mutation belong to the core. |
| Weight odds by bet or player | The game requires random dice outcomes, not weighted wins/losses. |
| Store bet history now | Not in scope. |
