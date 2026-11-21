use crate::core::effects::EffectDefinition;

/// What a market product is, for grouping in the shop (ADR 0018 rule 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductCategory {
    /// Roasted beans, sold by the bag.
    Bean,
    /// Pre-ground coffee, sold by the bag.
    Ground,
    /// A durable device with a lifespan.
    Equipment,
    /// Single-use supplies.
    Consumable,
}

impl ProductCategory {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Bean => "bean",
            Self::Ground => "ground",
            Self::Equipment => "equipment",
            Self::Consumable => "consumable",
        }
    }
}

/// One entry of the static market catalogue (ADR 0018 rule 4).
///
/// The price is the final amount in whole Myanmar Kyats. The catalogue stores
/// no currency field and converts nothing at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ProductCategory,
    pub price: u64,
    /// Cups or uses the copy lasts. A device states how many drinks it brews
    /// before it is worn out; a bag states how many cups it yields.
    pub lifespan_cups: u64,
    /// Cafe base ids this device can brew (ADR 0019). Empty when it brews
    /// nothing.
    pub brews: &'static [&'static str],
    /// Effects active while the item exists (ADR 0017).
    pub effects: &'static [EffectDefinition],
}

impl Product {
    /// Whether this product can brew the given cafe base id.
    pub fn brews_base(&self, base_id: &str) -> bool {
        self.brews.iter().any(|candidate| *candidate == base_id)
    }
}
