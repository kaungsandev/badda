//! The in-memory cafe shift (ADR 0014).
//!
//! The domain never reads a clock: the service passes the elapsed duration in,
//! and the shift derives every arrival from it.

use std::collections::VecDeque;
use std::time::Duration;

use crate::core::error::AppError;
use crate::core::result::AppResult;

use super::order::{Component, Order, OrderId};
use super::ports::RandomSource;
use super::recipe::ActiveOrder;

/// Length of the part-time shift: 10:00 on the clock.
pub const SHIFT_LENGTH: Duration = Duration::from_secs(10 * 60);

/// Cups that must be served for the full payout.
pub const TARGET_ORDERS: u32 = 25;

/// Waiting tickets the counter holds. The cup being built is not counted.
pub const QUEUE_CAPACITY: usize = 5;

/// Shortest and longest gap between two arrivals, in whole seconds.
pub const ARRIVAL_MIN_SECONDS: u32 = 5;
pub const ARRIVAL_MAX_SECONDS: u32 = 10;

/// Payout share of the served revenue, in percent.
pub const PAYOUT_PERCENT: u64 = 1;

/// One cafe shift: the queue, the active cup and the served totals.
#[derive(Debug, Clone)]
pub struct Shift {
    elapsed: Duration,
    next_arrival: Duration,
    waiting: VecDeque<Order>,
    active: Option<ActiveOrder>,
    served: u32,
    revenue: u64,
    finished: bool,
    abandoned: bool,
    next_order_id: u32,
}

impl Shift {
    /// Opens a shift and admits the first customer at 0:00.
    pub fn start(rng: &dyn RandomSource) -> Self {
        let mut shift = Self {
            elapsed: Duration::ZERO,
            next_arrival: Duration::ZERO,
            waiting: VecDeque::with_capacity(QUEUE_CAPACITY),
            active: None,
            served: 0,
            revenue: 0,
            finished: false,
            abandoned: false,
            next_order_id: 1,
        };

        shift.advance(Duration::ZERO, rng);

        shift
    }

    /// Moves the shift to `elapsed`, admitting every customer whose arrival
    /// time has passed.
    ///
    /// A shift that reaches its length closes and discards the queue; customers
    /// that would have arrived after the close are not generated.
    pub fn advance(&mut self, elapsed: Duration, rng: &dyn RandomSource) {
        if self.finished {
            return;
        }

        if elapsed >= SHIFT_LENGTH {
            self.close();
            return;
        }

        self.elapsed = elapsed;

        while self.next_arrival <= self.elapsed {
            self.enqueue(rng);

            let gap = rng.seconds(ARRIVAL_MIN_SECONDS, ARRIVAL_MAX_SECONDS).max(1);
            self.next_arrival += Duration::from_secs(u64::from(gap));
        }
    }

    /// Takes the waiting ticket with `order_id` into the build area.
    pub fn accept(&mut self, order_id: u32) -> AppResult<()> {
        if self.finished {
            return Err(AppError::CafeShiftFinished);
        }

        if self.active.is_some() {
            return Err(AppError::CafeOrderInProgress);
        }

        let index = self
            .waiting
            .iter()
            .position(|order| order.id().value() == order_id)
            .ok_or(AppError::CafeOrderNotQueued)?;

        let order = self
            .waiting
            .remove(index)
            .ok_or(AppError::CafeOrderNotQueued)?;

        self.active = Some(ActiveOrder::new(order));

        Ok(())
    }

    /// Places one component, or serves the cup on the closing step.
    ///
    /// A step that does not match the required order, or an option that does not
    /// match the ticket, is rejected without advancing.
    pub fn add_component(&mut self, component: Component, option_id: &str) -> AppResult<()> {
        if self.finished {
            return Err(AppError::CafeShiftFinished);
        }

        let next = match &self.active {
            Some(active) => active.next_component(),
            None => return Err(AppError::CafeNoActiveOrder),
        };

        if next != component {
            return Err(AppError::CafeWrongComponent);
        }

        if component == Component::Serve {
            let price = match &self.active {
                Some(active) => active.order().price(),
                None => return Err(AppError::CafeNoActiveOrder),
            };

            self.served += 1;
            self.revenue = self.revenue.saturating_add(price);
            self.active = None;

            return Ok(());
        }

        let expected = match &self.active {
            Some(active) => active.order().option_for(component),
            None => return Err(AppError::CafeNoActiveOrder),
        }
        .ok_or(AppError::CafeWrongComponent)?;

        if option_id != expected.id {
            return Err(AppError::CafeWrongComponent);
        }

        if let Some(active) = self.active.as_mut() {
            active.push(component, expected);
        }

        Ok(())
    }

    /// Ends the shift before its length. The payout is halved.
    pub fn abandon(&mut self) -> AppResult<()> {
        if self.finished {
            return Err(AppError::CafeShiftFinished);
        }

        self.abandoned = true;
        self.close();

        Ok(())
    }

    pub fn remaining(&self) -> Duration {
        SHIFT_LENGTH.saturating_sub(self.elapsed)
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn served(&self) -> u32 {
        self.served
    }

    pub fn target(&self) -> u32 {
        TARGET_ORDERS
    }

    pub fn waiting(&self) -> &VecDeque<Order> {
        &self.waiting
    }

    pub fn active(&self) -> Option<&ActiveOrder> {
        self.active.as_ref()
    }

    /// One percent of the served revenue, floored, then halved when fewer than
    /// twenty-five cups were served or the shift was left early.
    pub fn payout(&self) -> u64 {
        let share = self.revenue.saturating_mul(PAYOUT_PERCENT) / 100;

        if self.abandoned || self.served < TARGET_ORDERS {
            share / 2
        } else {
            share
        }
    }

    fn enqueue(&mut self, rng: &dyn RandomSource) {
        if self.waiting.len() >= QUEUE_CAPACITY {
            return;
        }

        let order = Order::generate(rng, OrderId::new(self.next_order_id));
        self.next_order_id += 1;
        self.waiting.push_back(order);
    }

    fn close(&mut self) {
        self.elapsed = SHIFT_LENGTH;
        self.finished = true;
        self.waiting.clear();
        self.active = None;
    }
}
