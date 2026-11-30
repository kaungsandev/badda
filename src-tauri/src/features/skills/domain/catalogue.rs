//! The static skills catalogue.
//!
//! Every course has an authored base cost of 10,000 Ks in this iteration. A
//! course can override it later without changing the level-cost rule.

use crate::core::effects::{
    EffectDefinition, EffectDomain, EffectOperation, EffectTarget, StackingRule,
};

use super::{Skill, SkillCategory, SkillId};

const DEFAULT_BASE_COST: u64 = 10_000;

/// One level-1 effect of a course. Chance is always 100: a learned skill is a
/// permanent player asset and always applies (ADR 0021).
fn effect(id: &'static str, target: EffectTarget, value: i32) -> EffectDefinition {
    EffectDefinition {
        id,
        domain: EffectDomain::Cafe,
        target,
        operation: EffectOperation::Flat,
        value,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    }
}

fn course(
    id: &'static str,
    name: &'static str,
    category: SkillCategory,
    effects: Vec<EffectDefinition>,
) -> Skill {
    Skill::new(
        SkillId::new(id),
        name,
        category,
        DEFAULT_BASE_COST,
        effects,
    )
}

/// All courses, in display order. The catalogue is owned by this domain and
/// never read from storage.
pub fn all() -> Vec<Skill> {
    vec![
        course(
            "espresso-machine-operation",
            "Espresso Machine Operation Certificate",
            SkillCategory::Technical,
            vec![
                effect(
                    "espresso-machine-operation-brew-speed",
                    EffectTarget::BrewSpeed,
                    1,
                ),
                effect(
                    "espresso-machine-operation-waste-chance",
                    EffectTarget::WasteChance,
                    -1,
                ),
            ],
        ),
        course(
            "grinder-calibration",
            "Grinder Calibration & Dialing-In",
            SkillCategory::Technical,
            vec![effect(
                "grinder-calibration-drink-quality",
                EffectTarget::DrinkQuality,
                1,
            )],
        ),
        course(
            "milk-steaming",
            "Milk Steaming & Microfoam Texturing",
            SkillCategory::Technical,
            vec![
                effect("milk-steaming-drink-quality", EffectTarget::DrinkQuality, 1),
                effect("milk-steaming-sale-price", EffectTarget::SalePrice, 1),
            ],
        ),
        course(
            "specialty-beverage-preparation",
            "Espresso & Specialty Beverage Preparation",
            SkillCategory::Technical,
            vec![
                effect(
                    "specialty-beverage-brew-speed",
                    EffectTarget::BrewSpeed,
                    1,
                ),
                effect(
                    "specialty-beverage-drink-quality",
                    EffectTarget::DrinkQuality,
                    1,
                ),
            ],
        ),
        course(
            "latte-art-fundamentals",
            "Latte Art Fundamentals — Heart, Tulip, Rosetta",
            SkillCategory::Technical,
            vec![effect(
                "latte-art-fundamentals-sale-price",
                EffectTarget::SalePrice,
                2,
            )],
        ),
        course(
            "manual-brewing-methods",
            "Manual Brewing Methods — Pour-over, French Press, AeroPress, Cold Brew",
            SkillCategory::Technical,
            vec![
                effect(
                    "manual-brewing-drink-quality",
                    EffectTarget::DrinkQuality,
                    1,
                ),
                effect("manual-brewing-sale-price", EffectTarget::SalePrice, 1),
            ],
        ),
        course(
            "coffee-cupping",
            "Coffee Cupping & Quality Assessment",
            SkillCategory::Technical,
            vec![
                effect("coffee-cupping-drink-quality", EffectTarget::DrinkQuality, 2),
                effect("coffee-cupping-waste-chance", EffectTarget::WasteChance, -1),
            ],
        ),
        course(
            "equipment-care",
            "Equipment Care, Backflushing & Steam Wand Purge",
            SkillCategory::Operations,
            vec![
                effect("equipment-care-waste-chance", EffectTarget::WasteChance, -2),
                effect("equipment-care-brew-speed", EffectTarget::BrewSpeed, 1),
            ],
        ),
        course(
            "opening-closing-routines",
            "Opening/Closing Routines & Station Organization",
            SkillCategory::Operations,
            vec![
                effect(
                    "opening-closing-brew-speed",
                    EffectTarget::BrewSpeed,
                    1,
                ),
                effect(
                    "opening-closing-waste-chance",
                    EffectTarget::WasteChance,
                    -1,
                ),
            ],
        ),
        course(
            "pos-cash-handling",
            "POS Operation & Cash Handling",
            SkillCategory::Operations,
            vec![effect(
                "pos-cash-handling-payout-percent",
                EffectTarget::PayoutPercent,
                1,
            )],
        ),
        course(
            "rush-period-time-management",
            "Rush Period Time Management",
            SkillCategory::Operations,
            vec![effect(
                "rush-period-time-management-brew-speed",
                EffectTarget::BrewSpeed,
                2,
            )],
        ),
        course(
            "customer-communication",
            "Customer Communication & Active Listening",
            SkillCategory::People,
            vec![effect(
                "customer-communication-sale-price",
                EffectTarget::SalePrice,
                1,
            )],
        ),
        course(
            "service-recommendations",
            "Friendly Service & Product Recommendations",
            SkillCategory::People,
            vec![effect(
                "service-recommendations-sale-price",
                EffectTarget::SalePrice,
                2,
            )],
        ),
        course(
            "complaint-handling",
            "Complaint & Difficult Customer Handling",
            SkillCategory::People,
            vec![
                effect("complaint-handling-waste-chance", EffectTarget::WasteChance, -1),
                effect(
                    "complaint-handling-payout-percent",
                    EffectTarget::PayoutPercent,
                    1,
                ),
            ],
        ),
        course(
            "teamwork-reliability",
            "Teamwork, Reliability & Composure Under Pressure",
            SkillCategory::People,
            vec![
                effect("teamwork-reliability-brew-speed", EffectTarget::BrewSpeed, 1),
                effect(
                    "teamwork-reliability-payout-percent",
                    EffectTarget::PayoutPercent,
                    1,
                ),
            ],
        ),
    ]
}
