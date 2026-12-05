use chrono::NaiveDate;

use super::{BankAccount, FixedDeposit, Loan};

/// Fresh bank state after one read or command (ADR 0025).
///
/// Every command answers this shape, so the screen never guesses a balance, a
/// maturity or a loan charge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankOverview {
    pub timezone: String,
    pub today: NaiveDate,
    pub account: BankAccount,
    pub wallet_balance: u64,
    pub deposits: Vec<FixedDeposit>,
    pub loan: Option<Loan>,
}
