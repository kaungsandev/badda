use std::sync::Arc;

use chrono::{Days, NaiveDate};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::{AuthPort, WalletPort};

use crate::features::bank::domain::{
    accrue, find_plan, max_loan, BankOverview, BankRepository, BankSnapshot, Clock,
    DepositStatus, FixedDeposit, Loan, LoanStatus, LOAN_RATE_BPS,
};

/// Use cases of the bank (ADR 0025).
///
/// The service owns the sequence: it asks `AuthPort` for the account timezone,
/// `Clock` for the local day, the repository for the stored state, applies the
/// pure accrual, then performs the requested money movement. It never writes
/// `wallet_balances`; every wallet movement goes through `WalletPort`.
pub struct BankService {
    repository: Arc<dyn BankRepository>,
    wallet: Arc<dyn WalletPort>,
    auth: Arc<dyn AuthPort>,
    clock: Arc<dyn Clock>,
}

impl BankService {
    pub fn new(
        repository: Arc<dyn BankRepository>,
        wallet: Arc<dyn WalletPort>,
        auth: Arc<dyn AuthPort>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            repository,
            wallet,
            auth,
            clock,
        }
    }

    /// The fresh overview, after applying every missed local midnight.
    pub fn overview(&self, user_id: &str) -> AppResult<BankOverview> {
        let (timezone, today, snapshot) = self.refresh(user_id)?;
        let wallet_balance = self.wallet.balance(user_id)?;

        Ok(BankOverview {
            timezone,
            today,
            account: snapshot.account,
            wallet_balance,
            deposits: snapshot.deposits,
            loan: snapshot.loan,
        })
    }

    /// Moves wallet money into the regular saving.
    pub fn deposit_regular(&self, user_id: &str, amount: u64) -> AppResult<BankOverview> {
        require_amount(amount)?;

        let (_timezone, _today, mut snapshot) = self.refresh(user_id)?;

        let new_balance = snapshot
            .account
            .balance
            .checked_add(amount)
            .ok_or_else(amount_too_large)?;

        self.wallet.spend(user_id, amount)?;

        snapshot.account.balance = new_balance;

        if let Err(error) = self.repository.save(user_id, &snapshot) {
            if let Err(refund) = self.wallet.credit(user_id, amount) {
                tracing::error!(%refund, "bank deposit refund could not be credited");
            }

            return Err(error);
        }

        self.overview(user_id)
    }

    /// Moves regular saving money back to the wallet.
    pub fn withdraw_regular(&self, user_id: &str, amount: u64) -> AppResult<BankOverview> {
        require_amount(amount)?;

        let (_timezone, _today, mut snapshot) = self.refresh(user_id)?;

        if snapshot.account.balance < amount {
            return Err(AppError::BankInsufficientSavings);
        }

        snapshot.account.balance -= amount;
        self.repository.save(user_id, &snapshot)?;

        match self.wallet.credit(user_id, amount) {
            Ok(_) => self.overview(user_id),
            Err(error) => {
                snapshot.account.balance = snapshot.account.balance.saturating_add(amount);

                if let Err(restore) = self.repository.save(user_id, &snapshot) {
                    tracing::error!(%restore, "bank withdrawal restore could not be written");
                }

                Err(error)
            }
        }
    }

    /// Opens one fixed deposit funded from the wallet.
    pub fn open_fixed(
        &self,
        user_id: &str,
        plan_id: &str,
        amount: u64,
    ) -> AppResult<BankOverview> {
        require_amount(amount)?;

        let plan = find_plan(plan_id).ok_or(AppError::BankUnknownPlan)?;

        let (_timezone, today, mut snapshot) = self.refresh(user_id)?;

        let maturity_day = today
            .checked_add_days(Days::new(u64::from(plan.duration_days)))
            .ok_or(AppError::BankClockUnavailable)?;

        self.wallet.spend(user_id, amount)?;

        snapshot.deposits.push(FixedDeposit {
            id: uuid::Uuid::new_v4().to_string(),
            plan_id: plan.id.to_owned(),
            plan_label: plan.label.to_owned(),
            principal: amount,
            value: amount,
            daily_rate_bps: plan.daily_rate_bps,
            duration_days: plan.duration_days,
            start_day: today,
            maturity_day,
            last_applied_day: today,
            status: DepositStatus::Open,
        });

        if let Err(error) = self.repository.save(user_id, &snapshot) {
            if let Err(refund) = self.wallet.credit(user_id, amount) {
                tracing::error!(%refund, "fixed deposit refund could not be credited");
            }

            return Err(error);
        }

        self.overview(user_id)
    }

    /// Borrows against the current regular saving and credits it there.
    pub fn borrow_loan(&self, user_id: &str, amount: u64) -> AppResult<BankOverview> {
        require_amount(amount)?;

        let (_timezone, today, mut snapshot) = self.refresh(user_id)?;

        if snapshot.loan.is_some() {
            return Err(AppError::BankLoanAlreadyActive);
        }

        if amount > max_loan(snapshot.account.balance) {
            return Err(AppError::BankLoanLimitExceeded);
        }

        snapshot.account.balance = snapshot
            .account
            .balance
            .checked_add(amount)
            .ok_or_else(amount_too_large)?;

        snapshot.loan = Some(Loan {
            id: uuid::Uuid::new_v4().to_string(),
            principal: amount,
            outstanding: amount,
            daily_rate_bps: LOAN_RATE_BPS,
            arrears: 0,
            start_day: today,
            last_charge_day: today,
            status: LoanStatus::Active,
        });

        self.repository.save(user_id, &snapshot)?;

        self.overview(user_id)
    }

    /// Repays loan interest first, then the outstanding principal.
    pub fn repay_loan(&self, user_id: &str, amount: u64) -> AppResult<BankOverview> {
        require_amount(amount)?;

        let (_timezone, _today, mut snapshot) = self.refresh(user_id)?;

        let owed = match snapshot.loan.as_ref() {
            Some(loan) => loan.arrears.saturating_add(loan.outstanding),
            None => return Err(AppError::BankNoActiveLoan),
        };

        if amount > owed {
            return Err(AppError::validation(
                "amount",
                "Repay no more than the outstanding debt.",
            ));
        }

        if amount > snapshot.account.balance {
            return Err(AppError::BankInsufficientSavings);
        }

        snapshot.account.balance -= amount;

        if let Some(loan) = snapshot.loan.as_mut() {
            let mut remaining = amount;

            let to_arrears = remaining.min(loan.arrears);
            loan.arrears -= to_arrears;
            remaining -= to_arrears;

            let to_principal = remaining.min(loan.outstanding);
            loan.outstanding -= to_principal;

            if loan.outstanding == 0 && loan.arrears == 0 {
                loan.status = LoanStatus::Repaid;
            }
        }

        self.repository.save(user_id, &snapshot)?;

        self.overview(user_id)
    }

    /// Ensures the account exists, applies every missed day and persists it.
    fn refresh(&self, user_id: &str) -> AppResult<(String, NaiveDate, BankSnapshot)> {
        let timezone = self.auth.timezone(user_id)?;
        let today = self.clock.today(&timezone)?;

        self.repository.ensure_account(user_id, today)?;

        let stored = self.repository.load(user_id)?;
        let accrued = accrue(stored.clone(), today)?;

        if accrued != stored {
            self.repository.save(user_id, &accrued)?;
        }

        Ok((timezone, today, accrued))
    }
}

/// Every money amount is a whole Kyat greater than zero (ADR 0025 rule 16).
fn require_amount(amount: u64) -> AppResult<()> {
    if amount == 0 {
        return Err(AppError::validation(
            "amount",
            "Enter an amount greater than zero.",
        ));
    }

    Ok(())
}

fn amount_too_large() -> AppError {
    AppError::validation("amount", "That amount is too large.")
}
