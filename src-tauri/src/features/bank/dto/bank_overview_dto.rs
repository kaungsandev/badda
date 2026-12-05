use serde::{Deserialize, Serialize};

use crate::features::bank::domain::{
    interest, max_loan, BankOverview, FixedDeposit, FixedPlan, Loan, FIXED_PLANS,
    REGULAR_RATE_BPS,
};

/// One offered fixed plan as it crosses the IPC boundary (ADR 0025).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixedPlanDto {
    pub id: String,
    pub label: String,
    pub daily_rate_percent: u32,
    pub duration_days: u32,
}

impl From<&FixedPlan> for FixedPlanDto {
    fn from(plan: &FixedPlan) -> Self {
        Self {
            id: plan.id.to_owned(),
            label: plan.label.to_owned(),
            daily_rate_percent: plan.daily_rate_bps / 100,
            duration_days: plan.duration_days,
        }
    }
}

/// One fixed deposit as it crosses the IPC boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixedDepositDto {
    pub id: String,
    pub plan_id: String,
    pub plan_label: String,
    pub principal: u64,
    pub value: u64,
    pub daily_rate_percent: u32,
    pub duration_days: u32,
    pub start_day: String,
    pub maturity_day: String,
    pub status: String,
}

impl From<&FixedDeposit> for FixedDepositDto {
    fn from(deposit: &FixedDeposit) -> Self {
        Self {
            id: deposit.id.clone(),
            plan_id: deposit.plan_id.clone(),
            plan_label: deposit.plan_label.clone(),
            principal: deposit.principal,
            value: deposit.value,
            daily_rate_percent: deposit.daily_rate_bps / 100,
            duration_days: deposit.duration_days,
            start_day: format_day(deposit.start_day),
            maturity_day: format_day(deposit.maturity_day),
            status: deposit.status.as_str().to_owned(),
        }
    }
}

/// The active loan as it crosses the IPC boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanDto {
    pub principal: u64,
    pub outstanding: u64,
    pub arrears: u64,
    pub daily_rate_percent: u32,
    pub daily_charge: u64,
    pub start_day: String,
}

impl From<&Loan> for LoanDto {
    fn from(loan: &Loan) -> Self {
        Self {
            principal: loan.principal,
            outstanding: loan.outstanding,
            arrears: loan.arrears,
            daily_rate_percent: loan.daily_rate_bps / 100,
            daily_charge: interest(loan.outstanding, loan.daily_rate_bps),
            start_day: format_day(loan.start_day),
        }
    }
}

/// Response of every bank command (ADR 0025).
///
/// The UI renders this fresh state instead of guessing a balance, a maturity or
/// a charge. `dailyInterest`, `loanLimit` and `dailyCharge` are computed here so
/// the UI performs no money arithmetic.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BankOverviewDto {
    pub timezone: String,
    pub today: String,
    pub regular_balance: u64,
    pub wallet_balance: u64,
    pub daily_interest: u64,
    pub loan_limit: u64,
    pub plans: Vec<FixedPlanDto>,
    pub deposits: Vec<FixedDepositDto>,
    pub loan: Option<LoanDto>,
}

impl From<BankOverview> for BankOverviewDto {
    fn from(overview: BankOverview) -> Self {
        Self {
            timezone: overview.timezone,
            today: format_day(overview.today),
            regular_balance: overview.account.balance,
            wallet_balance: overview.wallet_balance,
            daily_interest: interest(overview.account.balance, REGULAR_RATE_BPS),
            loan_limit: max_loan(overview.account.balance),
            plans: FIXED_PLANS.iter().map(FixedPlanDto::from).collect(),
            deposits: overview
                .deposits
                .iter()
                .map(FixedDepositDto::from)
                .collect(),
            loan: overview.loan.as_ref().map(LoanDto::from),
        }
    }
}

fn format_day(day: chrono::NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}
