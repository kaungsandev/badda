use chrono::NaiveDate;

/// One player's regular saving account (ADR 0025).
///
/// `last_accrual_day` is the last local day whose interest has been applied.
/// The next read applies every day after it in order, which is what makes a
/// closed application catch up without a background task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccount {
    pub balance: u64,
    pub last_accrual_day: NaiveDate,
}

impl BankAccount {
    pub fn new(balance: u64, last_accrual_day: NaiveDate) -> Self {
        Self {
            balance,
            last_accrual_day,
        }
    }
}
