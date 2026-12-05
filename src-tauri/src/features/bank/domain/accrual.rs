use chrono::NaiveDate;

use crate::core::error::AppError;
use crate::core::result::AppResult;

use super::{BankAccount, DepositStatus, FixedDeposit, Loan, LoanStatus};

/// Daily regular-saving rate in basis points: `500` is 5 %.
pub const REGULAR_RATE_BPS: u32 = 500;

/// Daily loan rate in basis points: `700` is 7 %.
pub const LOAN_RATE_BPS: u32 = 700;

/// One player's whole bank state, loaded together so one accrual pass can
/// update the account, every deposit and the active loan (ADR 0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankSnapshot {
    pub account: BankAccount,
    pub deposits: Vec<FixedDeposit>,
    pub loan: Option<Loan>,
}

/// Whole-Kyat interest from a daily basis-point rate, rounded down.
pub fn interest(amount: u64, rate_bps: u32) -> u64 {
    amount.saturating_mul(u64::from(rate_bps)) / 10_000
}

/// Maximum principal a loan may take against one regular-saving balance.
pub fn max_loan(regular_balance: u64) -> u64 {
    regular_balance.saturating_mul(100)
}

/// Applies every missing local day in order and collects any loan arrears.
///
/// A day already applied is never applied again; a `today` at or before
/// `last_accrual_day` writes nothing. The pure function never reads a clock and
/// never touches storage, so day handling is decided by its inputs alone.
pub fn accrue(mut snapshot: BankSnapshot, today: NaiveDate) -> AppResult<BankSnapshot> {
    if today > snapshot.account.last_accrual_day {
        let mut day = snapshot
            .account
            .last_accrual_day
            .succ_opt()
            .ok_or(AppError::BankClockUnavailable)?;

        loop {
            apply_day(&mut snapshot, day);

            if day == today {
                break;
            }

            day = day.succ_opt().ok_or(AppError::BankClockUnavailable)?;
        }

        snapshot.account.last_accrual_day = today;
    }

    collect_arrears(&mut snapshot);

    Ok(snapshot)
}

/// One local midnight: regular interest, fixed deposits, then the loan.
fn apply_day(snapshot: &mut BankSnapshot, day: NaiveDate) {
    let account = &mut snapshot.account;

    account.balance =
        account.balance.saturating_add(interest(account.balance, REGULAR_RATE_BPS));

    for deposit in &mut snapshot.deposits {
        if deposit.status != DepositStatus::Open {
            continue;
        }

        if day > deposit.last_applied_day && day <= deposit.maturity_day {
            deposit.value = deposit
                .value
                .saturating_add(interest(deposit.value, deposit.daily_rate_bps));
            deposit.last_applied_day = day;
        }

        if day >= deposit.maturity_day {
            account.balance = account.balance.saturating_add(deposit.value);
            deposit.status = DepositStatus::Matured;
        }
    }

    if let Some(loan) = snapshot.loan.as_mut() {
        if loan.status == LoanStatus::Active {
            settle_arrears(loan, &mut account.balance);

            if day > loan.last_charge_day {
                let charge = interest(loan.outstanding, loan.daily_rate_bps);

                if charge > account.balance {
                    loan.arrears = loan.arrears.saturating_add(charge - account.balance);
                    account.balance = 0;
                } else {
                    account.balance -= charge;
                }

                loan.last_charge_day = day;
            }
        }
    }
}

/// Any regular saving a player holds pays outstanding loan interest first.
fn collect_arrears(snapshot: &mut BankSnapshot) {
    if let Some(loan) = snapshot.loan.as_mut() {
        if loan.status == LoanStatus::Active {
            settle_arrears(loan, &mut snapshot.account.balance);
        }
    }
}

fn settle_arrears(loan: &mut Loan, balance: &mut u64) {
    let paid = (*balance).min(loan.arrears);

    *balance -= paid;
    loan.arrears -= paid;
}
