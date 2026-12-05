use crate::core::error::AppError;
use crate::core::result::AppResult;

/// A placed dice bet, in whole game units (ADR 0024).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiceBet {
    pub above: u64,
    pub below: u64,
    pub equal: u64,
}

impl DiceBet {
    /// The whole stake of every box, checked for overflow.
    pub fn total(&self) -> AppResult<u64> {
        self.above
            .checked_add(self.below)
            .and_then(|sum| sum.checked_add(self.equal))
            .ok_or(AppError::validation(
                "bet",
                "The bet amount is too large.",
            ))
    }

    /// The total stake, rejecting a round without any money on the table.
    pub fn validate(&self) -> AppResult<u64> {
        let total = self.total()?;

        if total == 0 {
            return Err(AppError::validation("bet", "Place at least one bet."));
        }

        Ok(total)
    }
}

/// Which side of 7 the two-dice total landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiceOutcome {
    Above,
    Below,
    Equal,
}

impl DiceOutcome {
    /// Classifies a total of two six-sided dice: `2..=6` below, `7` equal,
    /// `8..=12` above.
    pub fn of_total(total: u8) -> Self {
        match total {
            2..=6 => Self::Below,
            7 => Self::Equal,
            _ => Self::Above,
        }
    }

    /// Stable string used on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Below => "below",
            Self::Equal => "equal",
        }
    }
}

/// The resolved result of one dice roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiceRound {
    pub die_one: u8,
    pub die_two: u8,
    pub total: u8,
    pub outcome: DiceOutcome,
    pub stake: u64,
    pub payout: u64,
    pub balance: u64,
}

/// The return of a bet that won, stake included, or `0` when it lost.
///
/// Above and below pay x1.95 (`stake * 195 / 100`), equal pays x5. Integer
/// division rounds the fractional return down (ADR 0024).
pub fn payout_for(bet: DiceBet, outcome: DiceOutcome) -> u64 {
    let above = if matches!(outcome, DiceOutcome::Above) {
        bet.above.saturating_mul(195) / 100
    } else {
        0
    };
    let below = if matches!(outcome, DiceOutcome::Below) {
        bet.below.saturating_mul(195) / 100
    } else {
        0
    };
    let equal = if matches!(outcome, DiceOutcome::Equal) {
        bet.equal.saturating_mul(5)
    } else {
        0
    };

    above.saturating_add(below).saturating_add(equal)
}
