mod account;
mod accrual;
mod deposit;
mod fixed_plan;
mod loan;
mod ports;
mod view;

pub use account::BankAccount;
pub use accrual::{accrue, interest, max_loan, BankSnapshot, LOAN_RATE_BPS, REGULAR_RATE_BPS};
pub use deposit::{DepositStatus, FixedDeposit};
pub use fixed_plan::{find_plan, FixedPlan, FIXED_PLANS};
pub use loan::{Loan, LoanStatus};
pub use ports::{BankRepository, Clock};
pub use view::BankOverview;
