use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use crate::features::za::domain::{BlackjackRound, RandomSource};

/// A settled payout that the wallet has not accepted yet.
struct PendingPayout {
    user_id: String,
    amount: u64,
}

/// Everything the blackjack service guards behind one mutex.
#[derive(Default)]
struct Runtime {
    rounds: HashMap<String, BlackjackRound>,
    pending_payouts: Vec<PendingPayout>,
}

/// What the command layer needs to answer: the round (if any) and the balance.
pub struct BlackjackView {
    pub round: Option<BlackjackRound>,
    pub balance: u64,
}

/// Use cases of `za` blackjack (ADR 0026).
///
/// One active or finished round is held in memory per account. Every wallet
/// movement goes through `WalletPort`; the service never touches storage.
pub struct BlackjackService {
    random: Arc<dyn RandomSource>,
    wallet: Arc<dyn WalletPort>,
    runtime: Mutex<Runtime>,
}

impl BlackjackService {
    pub fn new(random: Arc<dyn RandomSource>, wallet: Arc<dyn WalletPort>) -> Self {
        Self {
            random,
            wallet,
            runtime: Mutex::new(Runtime::default()),
        }
    }

    /// Debits the bet, deals a fresh round and settles it if it ends at once.
    pub fn deal(&self, user_id: &str, bet: u64) -> AppResult<BlackjackView> {
        if bet == 0 {
            return Err(AppError::ZaInvalidBet);
        }

        let mut runtime = self.runtime();
        self.flush_pending(&mut runtime.pending_payouts)?;

        if runtime
            .rounds
            .get(user_id)
            .is_some_and(|round| !round.is_finished())
        {
            return Err(AppError::ZaHandInProgress);
        }

        self.wallet.spend(user_id, bet)?;

        let mut round = match BlackjackRound::deal(self.random.as_ref(), bet) {
            Ok(round) => round,
            Err(error) => {
                if let Err(refund_error) = self.wallet.credit(user_id, bet) {
                    tracing::error!(
                        %refund_error,
                        "za blackjack stake refund could not be credited"
                    );
                }

                return Err(error);
            }
        };

        let settlement = if round.is_finished() {
            self.record_settlement(user_id, &mut round, &mut runtime.pending_payouts)
        } else {
            Ok(())
        };

        runtime.rounds.insert(user_id.to_owned(), round);
        settlement?;

        self.snapshot(user_id, &runtime)
    }

    /// The current or last finished round, after retrying any pending payout.
    pub fn get(&self, user_id: &str) -> AppResult<BlackjackView> {
        let mut runtime = self.runtime();
        self.flush_pending(&mut runtime.pending_payouts)?;

        self.snapshot(user_id, &runtime)
    }

    pub fn hit(&self, user_id: &str) -> AppResult<BlackjackView> {
        self.act(user_id, |_service, round| round.hit())
    }

    pub fn stand(&self, user_id: &str) -> AppResult<BlackjackView> {
        self.act(user_id, |_service, round| round.stand())
    }

    pub fn double(&self, user_id: &str) -> AppResult<BlackjackView> {
        self.act(user_id, |service, round| {
            let cost = round.double_cost()?;
            service.wallet.spend(user_id, cost)?;

            if let Err(error) = round.double() {
                if let Err(refund_error) = service.wallet.credit(user_id, cost) {
                    tracing::error!(
                        %refund_error,
                        "za blackjack double refund could not be credited"
                    );
                }

                return Err(error);
            }

            Ok(())
        })
    }

    pub fn split(&self, user_id: &str) -> AppResult<BlackjackView> {
        self.act(user_id, |service, round| {
            let cost = round.split_cost()?;
            service.wallet.spend(user_id, cost)?;

            if let Err(error) = round.split() {
                if let Err(refund_error) = service.wallet.credit(user_id, cost) {
                    tracing::error!(
                        %refund_error,
                        "za blackjack split refund could not be credited"
                    );
                }

                return Err(error);
            }

            Ok(())
        })
    }

    fn act<F>(&self, user_id: &str, action: F) -> AppResult<BlackjackView>
    where
        F: FnOnce(&Self, &mut BlackjackRound) -> AppResult<()>,
    {
        let mut runtime = self.runtime();
        self.flush_pending(&mut runtime.pending_payouts)?;

        let (outcome, finished) = {
            let round = runtime
                .rounds
                .get_mut(user_id)
                .ok_or(AppError::ZaNoActiveHand)?;

            let outcome = action(self, round);
            (outcome, round.is_finished())
        };

        outcome?;

        if finished {
            let Runtime {
                rounds,
                pending_payouts,
            } = &mut *runtime;
            let round = rounds
                .get_mut(user_id)
                .ok_or(AppError::ZaNoActiveHand)?;

            self.record_settlement(user_id, round, pending_payouts)?;
        }

        self.snapshot(user_id, &runtime)
    }

    /// Queues the round's total return once, then retries every queued payout.
    fn record_settlement(
        &self,
        user_id: &str,
        round: &mut BlackjackRound,
        pending: &mut Vec<PendingPayout>,
    ) -> AppResult<()> {
        let amount = round.payout();

        if amount > 0 {
            pending.push(PendingPayout {
                user_id: user_id.to_owned(),
                amount,
            });
        }

        self.flush_pending(pending)
    }

    fn flush_pending(&self, pending: &mut Vec<PendingPayout>) -> AppResult<()> {
        let mut flushed = 0;

        for index in 0..pending.len() {
            let (owner, amount) = {
                let item = &pending[index];
                (item.user_id.clone(), item.amount)
            };

            match self.wallet.credit(&owner, amount) {
                Ok(_) => flushed += 1,
                Err(error) => {
                    tracing::error!(
                        %error,
                        user_id = %owner,
                        amount,
                        "za blackjack payout could not be credited; it stays queued"
                    );

                    if flushed > 0 {
                        pending.drain(..flushed);
                    }

                    return Err(error);
                }
            }
        }

        if flushed > 0 {
            pending.drain(..flushed);
        }

        Ok(())
    }

    fn snapshot(&self, user_id: &str, runtime: &Runtime) -> AppResult<BlackjackView> {
        let balance = self.wallet.balance(user_id)?;

        Ok(BlackjackView {
            round: runtime.rounds.get(user_id).cloned(),
            balance,
        })
    }

    /// Locks the runtime, recovering a poisoned lock instead of panicking: the
    /// last committed round is still consistent.
    fn runtime(&self) -> MutexGuard<'_, Runtime> {
        match self.runtime.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                tracing::error!("za blackjack lock was poisoned; using the last committed state");
                poisoned.into_inner()
            }
        }
    }
}
