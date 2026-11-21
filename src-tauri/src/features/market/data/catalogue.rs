use crate::core::effects::{
    EffectDefinition, EffectDomain, EffectOperation, EffectTarget, StackingRule,
};
use crate::core::menu;

use crate::features::market::domain::{Product, ProductCategory};

/// The market catalogue (ADR 0018 rule 2).
///
/// Static data: no storage, no runtime mutation, no seeding. Adding a product
/// is an edit in this file. Prices are final amounts in whole Myanmar Kyats and
/// never convert at runtime (ADR 0018 rule 3).
///
/// Every effect is flat, applies every time (`chance_percent: 100`) and stacks
/// by addition with the other owned products. The cafe does not evaluate them
/// yet (ADR 0017 rule 12).
pub static PRODUCTS: [Product; 20] = [
    // ── Whole bean, roasted ────────────────────────────────────────────────
    Product {
        id: "whole_bean_100",
        name: "Whole Bean (100 cups)",
        category: ProductCategory::Bean,
        price: 85_000,
        lifespan_cups: 100,
        brews: &[],
        effects: &WHOLE_BEAN_EFFECTS,
    },
    Product {
        id: "whole_bean_300",
        name: "Whole Bean (300 cups)",
        category: ProductCategory::Bean,
        price: 240_000,
        lifespan_cups: 300,
        brews: &[],
        effects: &WHOLE_BEAN_EFFECTS,
    },
    Product {
        id: "whole_bean_500",
        name: "Whole Bean (500 cups)",
        category: ProductCategory::Bean,
        price: 375_000,
        lifespan_cups: 500,
        brews: &[],
        effects: &WHOLE_BEAN_EFFECTS,
    },
    // ── Coarse ground ──────────────────────────────────────────────────────
    Product {
        id: "coarse_ground_100",
        name: "Coarse Ground (100 cups)",
        category: ProductCategory::Ground,
        price: 80_000,
        lifespan_cups: 100,
        brews: &[],
        effects: &COARSE_GROUND_EFFECTS,
    },
    Product {
        id: "coarse_ground_300",
        name: "Coarse Ground (300 cups)",
        category: ProductCategory::Ground,
        price: 225_000,
        lifespan_cups: 300,
        brews: &[],
        effects: &COARSE_GROUND_EFFECTS,
    },
    Product {
        id: "coarse_ground_500",
        name: "Coarse Ground (500 cups)",
        category: ProductCategory::Ground,
        price: 350_000,
        lifespan_cups: 500,
        brews: &[],
        effects: &COARSE_GROUND_EFFECTS,
    },
    // ── Fine ground ────────────────────────────────────────────────────────
    Product {
        id: "fine_ground_100",
        name: "Fine Ground (100 cups)",
        category: ProductCategory::Ground,
        price: 90_000,
        lifespan_cups: 100,
        brews: &[],
        effects: &FINE_GROUND_EFFECTS,
    },
    Product {
        id: "fine_ground_300",
        name: "Fine Ground (300 cups)",
        category: ProductCategory::Ground,
        price: 255_000,
        lifespan_cups: 300,
        brews: &[],
        effects: &FINE_GROUND_EFFECTS,
    },
    Product {
        id: "fine_ground_500",
        name: "Fine Ground (500 cups)",
        category: ProductCategory::Ground,
        price: 400_000,
        lifespan_cups: 500,
        brews: &[],
        effects: &FINE_GROUND_EFFECTS,
    },
    // ── Paper cups ─────────────────────────────────────────────────────────
    Product {
        id: "paper_cup_50",
        name: "Paper Cups (50)",
        category: ProductCategory::Consumable,
        price: 12_000,
        lifespan_cups: 50,
        brews: &[],
        effects: &CUP_PACK_EFFECTS,
    },
    Product {
        id: "paper_cup_100",
        name: "Paper Cups (100)",
        category: ProductCategory::Consumable,
        price: 22_000,
        lifespan_cups: 100,
        brews: &[],
        effects: &CUP_PACK_EFFECTS,
    },
    Product {
        id: "paper_cup_300",
        name: "Paper Cups (300)",
        category: ProductCategory::Consumable,
        price: 60_000,
        lifespan_cups: 300,
        brews: &[],
        effects: &CUP_PACK_EFFECTS,
    },
    Product {
        id: "paper_cup_500",
        name: "Paper Cups (500)",
        category: ProductCategory::Consumable,
        price: 95_000,
        lifespan_cups: 500,
        brews: &[],
        effects: &CUP_PACK_EFFECTS,
    },
    // ── Equipment ──────────────────────────────────────────────────────────
    Product {
        id: "manual_grinder",
        name: "Manual Grinder",
        category: ProductCategory::Equipment,
        price: 110_000,
        lifespan_cups: 1_000,
        brews: &[],
        effects: &GRINDER_EFFECTS,
    },
    Product {
        id: "hot_water_kettle",
        name: "Hot Water Kettle",
        category: ProductCategory::Equipment,
        price: 149_000,
        lifespan_cups: 10_000,
        brews: &[],
        effects: &KETTLE_EFFECTS,
    },
    Product {
        id: "brewing_machine",
        name: "Brewing Machine",
        category: ProductCategory::Equipment,
        price: 439_000,
        lifespan_cups: 5_000,
        brews: &[menu::ID_BREW, menu::ID_BLACK_COFFEE],
        effects: &MACHINE_EFFECTS,
    },
    Product {
        id: "pour_over_dripper",
        name: "Pour-over Dripper",
        category: ProductCategory::Equipment,
        price: 110_000,
        lifespan_cups: 300,
        brews: &[menu::ID_BREW, menu::ID_BLACK_COFFEE],
        effects: &POUR_OVER_EFFECTS,
    },
    Product {
        id: "french_press",
        name: "French Press",
        category: ProductCategory::Equipment,
        price: 146_000,
        lifespan_cups: 250,
        brews: &[menu::ID_BREW, menu::ID_BLACK_COFFEE],
        effects: &FRENCH_PRESS_EFFECTS,
    },
    Product {
        id: "moka_pot",
        name: "Moka Pot",
        category: ProductCategory::Equipment,
        price: 128_000,
        lifespan_cups: 425,
        brews: &[
            menu::ID_ESPRESSO,
            menu::ID_AMERICANO,
            menu::ID_CAPPUCCINO,
            menu::ID_LATTE,
            menu::ID_MOCHA,
            menu::ID_FLAT_WHITE,
            menu::ID_PICCOLO,
        ],
        effects: &MOKA_EFFECTS,
    },
    Product {
        id: "cold_brew_maker",
        name: "Cold-brew Maker",
        category: ProductCategory::Equipment,
        price: 139_000,
        lifespan_cups: 250,
        brews: &[menu::ID_COLD_BREW, menu::ID_SIGNATURE_ICED_COFFEE],
        effects: &COLD_BREW_EFFECTS,
    },
];

/// Every product, in catalogue order.
pub fn products() -> &'static [Product] {
    &PRODUCTS
}

/// One product by id, or `None` when it is not for sale.
pub fn find(product_id: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|product| product.id == product_id)
}

/// Bean and coarse-ground effects, shared by every bag size.
///
/// Buying a larger bag extends lifespan; it never multiplies the effect
/// (ADR 0017 rule 11).
static WHOLE_BEAN_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "whole_bean_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 1,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "whole_bean_waste_chance",
        domain: EffectDomain::Cafe,
        target: EffectTarget::WasteChance,
        operation: EffectOperation::Flat,
        value: -5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static COARSE_GROUND_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "coarse_ground_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 1,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "coarse_ground_waste_chance",
        domain: EffectDomain::Cafe,
        target: EffectTarget::WasteChance,
        operation: EffectOperation::Flat,
        value: -5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static FINE_GROUND_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "fine_ground_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 2,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "fine_ground_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: -5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static CUP_PACK_EFFECTS: [EffectDefinition; 1] = [EffectDefinition {
    id: "paper_cup_sale_price",
    domain: EffectDomain::Cafe,
    target: EffectTarget::SalePrice,
    operation: EffectOperation::Flat,
    value: 1,
    chance_percent: 100,
    stacking: StackingRule::Add,
    condition: None,
}];

static GRINDER_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "manual_grinder_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 3,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "manual_grinder_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: -10,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static KETTLE_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "hot_water_kettle_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: 10,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "hot_water_kettle_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 1,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static MACHINE_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "brewing_machine_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: 25,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "brewing_machine_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: -2,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static POUR_OVER_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "pour_over_dripper_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 4,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "pour_over_dripper_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: -10,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static FRENCH_PRESS_EFFECTS: [EffectDefinition; 2] = [
    EffectDefinition {
        id: "french_press_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 2,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "french_press_sale_price",
        domain: EffectDomain::Cafe,
        target: EffectTarget::SalePrice,
        operation: EffectOperation::Flat,
        value: 5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static MOKA_EFFECTS: [EffectDefinition; 3] = [
    EffectDefinition {
        id: "moka_pot_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 3,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "moka_pot_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: 5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "moka_pot_waste_chance",
        domain: EffectDomain::Cafe,
        target: EffectTarget::WasteChance,
        operation: EffectOperation::Flat,
        value: 5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];

static COLD_BREW_EFFECTS: [EffectDefinition; 3] = [
    EffectDefinition {
        id: "cold_brew_maker_drink_quality",
        domain: EffectDomain::Cafe,
        target: EffectTarget::DrinkQuality,
        operation: EffectOperation::Flat,
        value: 3,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "cold_brew_maker_brew_speed",
        domain: EffectDomain::Cafe,
        target: EffectTarget::BrewSpeed,
        operation: EffectOperation::Flat,
        value: -30,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
    EffectDefinition {
        id: "cold_brew_maker_sale_price",
        domain: EffectDomain::Cafe,
        target: EffectTarget::SalePrice,
        operation: EffectOperation::Flat,
        value: 5,
        chance_percent: 100,
        stacking: StackingRule::Add,
        condition: None,
    },
];
