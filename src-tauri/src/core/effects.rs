//! Effect definitions shared by every business (ADR 0017).
//!
//! A product carries a list of these while the item exists. Nothing evaluates
//! them in this iteration: they ship as data, and the first consumer arrives
//! with the player's own shop.
//!
//! The kernel holds no random generator. A feature that resolves a chance rolls
//! with its own `RandomSource` (ADR 0013) and passes the value to
//! [`roll_applies`].

/// The business a target belongs to. A consumer evaluates one domain only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectDomain {
    Cafe,
}

/// The stat an effect moves, inside its domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTarget {
    DrinkQuality,
    BrewSpeed,
    WasteChance,
    SalePrice,
}

/// How `value` is interpreted by the consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOperation {
    /// Add the signed value to the target's own unit.
    Flat,
    /// Add the signed value as a percentage of the target's base value.
    Percent,
}

/// How two effects on the same `(domain, target)` combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackingRule {
    /// Sum every value in the group.
    Add,
    /// Keep the signed value with the largest magnitude.
    Max,
    /// Keep the first value declared in the group.
    Unique,
}

/// One effect a product contributes while it exists (ADR 0017 rule 1).
///
/// Exactly eight fields: adding a business or a stat edits the enums above and
/// never this struct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectDefinition {
    /// Stable identifier of the definition, unique across the catalogue.
    pub id: &'static str,
    pub domain: EffectDomain,
    pub target: EffectTarget,
    pub operation: EffectOperation,
    /// Signed, so a minus effect is an ordinary value rather than a flag.
    pub value: i32,
    /// `0..=100`; `100` always applies and `0` never applies.
    pub chance_percent: u8,
    pub stacking: StackingRule,
    /// Reserved for a future condition. `None` for every definition today; a
    /// non-`None` value requires a new ADR (ADR 0017 rule 8).
    pub condition: Option<&'static str>,
}

impl EffectDomain {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Cafe => "cafe",
        }
    }
}

impl EffectTarget {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::DrinkQuality => "drink_quality",
            Self::BrewSpeed => "brew_speed",
            Self::WasteChance => "waste_chance",
            Self::SalePrice => "sale_price",
        }
    }
}

impl EffectOperation {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Percent => "percent",
        }
    }
}

impl StackingRule {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Max => "max",
            Self::Unique => "unique",
        }
    }
}

/// Whether an effect applies, given a uniform roll in `0..100`.
///
/// The caller produces `roll` from its own random source; the kernel never
/// holds a generator (ADR 0017 rule 10).
pub const fn roll_applies(chance_percent: u8, roll: u8) -> bool {
    roll < chance_percent
}
