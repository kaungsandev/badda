/// One fixed-saving plan offered by the bank (ADR 0025).
///
/// A plan is data only. The UI renders whatever the catalogue returns and never
/// branches on a plan id; adding a plan is one entry here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedPlan {
    pub id: &'static str,
    pub label: &'static str,
    /// Daily rate in basis points: `2000` is 20 %.
    pub daily_rate_bps: u32,
    pub duration_days: u32,
}

/// The plans currently offered (ADR 0025).
pub const FIXED_PLANS: &[FixedPlan] = &[FixedPlan {
    id: "starter",
    label: "Starter",
    daily_rate_bps: 2_000,
    duration_days: 7,
}];

/// Finds one offered plan by its stable id.
pub fn find_plan(id: &str) -> Option<FixedPlan> {
    FIXED_PLANS.iter().copied().find(|plan| plan.id == id)
}
