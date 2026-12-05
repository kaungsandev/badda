use std::sync::Arc;

use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use crate::features::za::domain::{payout_for, DiceBet, DiceOutcome, DiceRound, RandomSource};

/// Use cases of `za`: chance games with wallet stakes (ADR 0024).
pub struct ZaService {
    random: Arc<dyn RandomSource>,
    wallet: Arc<dyn WalletPort>,
}

impl ZaService {
    pub fn new(random: Arc<dyn RandomSource>, wallet: Arc<dyn WalletPort>) -> Self {
        Self { random, wallet }
    }

    /// Debits the total stake, rolls two dice and credits any winning return.
    ///
    /// The dice are drawn only from `RandomSource`; the stake never changes
    /// the distribution of the roll. A failed credit after a committed debit
    /// triggers one refund of the total stake through `credit`.
    pub fn play_dice(&self, user_id: &str, bet: DiceBet) -> AppResult<DiceRound> {
        let stake = bet.validate()?;
        let balance_after_stake = self.wallet.spend(user_id, stake)?;

        let die_one = self.random.die(6);
        let die_two = self.random.die(6);
        let total = die_one + die_two;
        let outcome = DiceOutcome::of_total(total);
        let payout = payout_for(bet, outcome);

        let balance = if payout == 0 {
            balance_after_stake
        } else {
            match self.wallet.credit(user_id, payout) {
                Ok(balance) => balance,
                Err(error) => {
                    if let Err(refund_error) = self.wallet.credit(user_id, stake) {
                        tracing::error!(%refund_error, "za stake refund could not be credited");
                    }
                    return Err(error);
                }
            }
        };

        Ok(DiceRound {
            die_one,
            die_two,
            total,
            outcome,
            stake,
            payout,
            balance,
        })
    }
}
