use chrono::NaiveDate;

/// Lifecycle of one fixed deposit (ADR 0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepositStatus {
    Open,
    Matured,
}

impl DepositStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Matured => "matured",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "open" => Some(Self::Open),
            "matured" => Some(Self::Matured),
            _ => None,
        }
    }
}

/// One fixed deposit opened against a plan (ADR 0025).
///
/// The rate and duration are copied from the plan at open, so the deposit keeps
/// its terms even when the catalogue is edited later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedDeposit {
    pub id: String,
    pub plan_id: String,
    pub plan_label: String,
    pub principal: u64,
    pub value: u64,
    pub daily_rate_bps: u32,
    pub duration_days: u32,
    pub start_day: NaiveDate,
    pub maturity_day: NaiveDate,
    pub last_applied_day: NaiveDate,
    pub status: DepositStatus,
}
