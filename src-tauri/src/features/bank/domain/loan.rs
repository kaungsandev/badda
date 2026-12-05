use chrono::NaiveDate;

/// Lifecycle of one loan (ADR 0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoanStatus {
    Active,
    Repaid,
}

impl LoanStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Repaid => "repaid",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "repaid" => Some(Self::Repaid),
            _ => None,
        }
    }
}

/// One loan (ADR 0025).
///
/// `outstanding` is the principal still owed; only a repayment reduces it.
/// `arrears` holds loan interest the regular saving could not cover on a past
/// midnight. It is paid from the regular saving whenever that balance holds
/// money.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loan {
    pub id: String,
    pub principal: u64,
    pub outstanding: u64,
    pub daily_rate_bps: u32,
    pub arrears: u64,
    pub start_day: NaiveDate,
    pub last_charge_day: NaiveDate,
    pub status: LoanStatus,
}
