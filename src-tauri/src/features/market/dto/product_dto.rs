use serde::{Deserialize, Serialize};

use crate::core::effects::EffectDefinition;

use crate::features::market::domain::Product;

/// One effect as it crosses the IPC boundary (ADR 0017).
///
/// Enum names travel as their stable strings so the UI never mirrors a Rust
/// enum discriminant.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectDto {
    pub id: String,
    pub domain: String,
    pub target: String,
    pub operation: String,
    pub value: i32,
    pub chance_percent: u8,
    pub stacking: String,
    pub condition: Option<String>,
}

impl From<&EffectDefinition> for EffectDto {
    fn from(effect: &EffectDefinition) -> Self {
        Self {
            id: effect.id.to_owned(),
            domain: effect.domain.as_str().to_owned(),
            target: effect.target.as_str().to_owned(),
            operation: effect.operation.as_str().to_owned(),
            value: effect.value,
            chance_percent: effect.chance_percent,
            stacking: effect.stacking.as_str().to_owned(),
            condition: effect.condition.map(str::to_owned),
        }
    }
}

/// One catalogue entry as it crosses the IPC boundary (ADR 0018).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub price: u64,
    pub lifespan_cups: u64,
    /// Cafe base ids the device can brew; empty when it brews nothing.
    pub brews: Vec<String>,
    pub effects: Vec<EffectDto>,
}

impl From<&Product> for ProductDto {
    fn from(product: &Product) -> Self {
        Self {
            id: product.id.to_owned(),
            name: product.name.to_owned(),
            category: product.category.as_str().to_owned(),
            price: product.price,
            lifespan_cups: product.lifespan_cups,
            brews: product.brews.iter().map(|id| (*id).to_owned()).collect(),
            effects: product.effects.iter().map(EffectDto::from).collect(),
        }
    }
}

/// Response of `market.list_products`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductListDto {
    pub products: Vec<ProductDto>,
}
