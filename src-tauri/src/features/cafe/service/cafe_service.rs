use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use crate::features::cafe::domain::{Component, RandomSource, Shift};

/// The clock anchor and the owner of the current (or last finished) shift.
///
/// `Instant` lives here, in the service layer; the domain receives only the
/// elapsed `Duration` (ADR 0014).
struct Session {
    started_at: Instant,
    shift: Shift,
    owner_id: String,
    /// Set when the closed shift's payout is queued, so it is queued once.
    payout_recorded: bool,
}

/// A closed shift whose payout has not reached the wallet yet.
struct PendingPayout {
    user_id: String,
    amount: u64,
}

/// Everything the service guards behind one mutex.
#[derive(Default)]
struct Runtime {
    session: Option<Session>,
    pending_payouts: Vec<PendingPayout>,
}

/// Use cases of the `cafe` feature: one method per command (ADR 0014).
///
/// The shift is opened for one account and credits that account's wallet when
/// it closes (ADR 0015).
pub struct CafeService {
    rng: Arc<dyn RandomSource>,
    wallet: Arc<dyn WalletPort>,
    runtime: Mutex<Runtime>,
}

impl CafeService {
    pub fn new(rng: Arc<dyn RandomSource>, wallet: Arc<dyn WalletPort>) -> Self {
        Self {
            rng,
            wallet,
            runtime: Mutex::new(Runtime::default()),
        }
    }

    /// Opens a shift owned by `user_id`. A finished shift is replaced; a running
    /// one is kept.
    pub fn start_shift(&self, user_id: &str) -> AppResult<Shift> {
        let mut runtime = self.runtime();

        // A finished shift still owns its payout: record it before the session
        // is replaced, then retry whatever the wallet rejected earlier.
        self.settle(&mut runtime);

        if let Some(current) = runtime.session.as_ref() {
            if !current.shift.is_finished() {
                return Err(AppError::CafeShiftAlreadyRunning);
            }
        }

        let shift = Shift::start(self.rng.as_ref());

        runtime.session = Some(Session {
            started_at: Instant::now(),
            shift: shift.clone(),
            owner_id: user_id.to_owned(),
            payout_recorded: false,
        });

        Ok(shift)
    }

    /// The current or last finished shift, advanced to now.
    pub fn get_shift(&self) -> Option<Shift> {
        let mut runtime = self.runtime();

        self.advance(&mut runtime);
        self.settle(&mut runtime);

        runtime
            .session
            .as_ref()
            .map(|session| session.shift.clone())
    }

    pub fn accept_order(&self, order_id: u32) -> AppResult<Shift> {
        let mut runtime = self.runtime();
        self.settle(&mut runtime);

        let outcome = match runtime.session.as_mut() {
            Some(current) => {
                current
                    .shift
                    .advance(current.started_at.elapsed(), self.rng.as_ref());

                current.shift.accept(order_id)
            }
            None => Err(AppError::CafeNoShift),
        };

        self.settle(&mut runtime);
        outcome?;

        snapshot(&runtime)
    }

    pub fn add_component(&self, component: Component, option_id: &str) -> AppResult<Shift> {
        let mut runtime = self.runtime();
        self.settle(&mut runtime);

        let outcome = match runtime.session.as_mut() {
            Some(current) => {
                current
                    .shift
                    .advance(current.started_at.elapsed(), self.rng.as_ref());

                current.shift.add_component(component, option_id)
            }
            None => Err(AppError::CafeNoShift),
        };

        self.settle(&mut runtime);
        outcome?;

        snapshot(&runtime)
    }

    pub fn abandon_shift(&self) -> AppResult<Shift> {
        let mut runtime = self.runtime();
        self.settle(&mut runtime);

        let outcome = match runtime.session.as_mut() {
            Some(current) => {
                current
                    .shift
                    .advance(current.started_at.elapsed(), self.rng.as_ref());

                current.shift.abandon()
            }
            None => Err(AppError::CafeNoShift),
        };

        self.settle(&mut runtime);
        outcome?;

        snapshot(&runtime)
    }

    /// Moves the session to now without touching the wallet.
    fn advance(&self, runtime: &mut Runtime) {
        if let Some(session) = runtime.session.as_mut() {
            session
                .shift
                .advance(session.started_at.elapsed(), self.rng.as_ref());
        }
    }

    /// Records a closed shift's payout once, then retries every queued payout.
    ///
    /// The record is taken before the credit is attempted, so a rejection
    /// delays the money without ever duplicating it. The queue survives a
    /// failed write and a replaced session, and is flushed on the next call.
    fn settle(&self, runtime: &mut Runtime) {
        let closed = runtime.session.as_mut().and_then(|session| {
            if !session.shift.is_finished() || session.payout_recorded {
                return None;
            }

            session.payout_recorded = true;

            Some((session.owner_id.clone(), session.shift.payout()))
        });

        if let Some((user_id, amount)) = closed {
            if amount > 0 {
                runtime
                    .pending_payouts
                    .push(PendingPayout { user_id, amount });
            }
        }

        let mut flushed = 0;

        for pending in &runtime.pending_payouts {
            match self.wallet.credit(&pending.user_id, pending.amount) {
                Ok(_) => flushed += 1,
                Err(error) => {
                    tracing::error!(
                        %error,
                        user_id = %pending.user_id,
                        amount = pending.amount,
                        "cafe payout could not be credited; it stays queued"
                    );
                    break;
                }
            }
        }

        if flushed > 0 {
            runtime.pending_payouts.drain(..flushed);
        }
    }

    /// Locks the runtime, recovering a poisoned lock instead of panicking: the
    /// session is replaced by the next `start_shift` anyway, and the last
    /// committed state is still consistent.
    fn runtime(&self) -> MutexGuard<'_, Runtime> {
        match self.runtime.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                tracing::error!("cafe shift lock was poisoned; using the last committed state");
                poisoned.into_inner()
            }
        }
    }
}

fn snapshot(runtime: &Runtime) -> AppResult<Shift> {
    runtime
        .session
        .as_ref()
        .map(|session| session.shift.clone())
        .ok_or(AppError::CafeNoShift)
}
