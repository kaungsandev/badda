pub mod commands;
mod data;
pub mod dto;
mod domain;
mod service;

use std::sync::Arc;

use tauri::{Builder, Wry};

use crate::core::result::AppResult;
use crate::core::traits::{InventoryPort, WalletPort};

use self::dto::{ProductDto, ProductListDto, PurchaseDto};
use self::service::{MarketService, Purchase};

/// Backend state of the `market` feature (ADR 0018).
///
/// Mounted by `app::state` as `MarketHandle`. The market owns no storage; it
/// reaches money through `WalletPort` (ADR 0016) and the inventory through
/// `InventoryPort`, never by importing those feature modules.
pub struct MarketState {
    service: MarketService,
}

impl MarketState {
    fn new(service: MarketService) -> Self {
        Self { service }
    }

    /// The static catalogue, mapped to its wire shape.
    pub fn list_products(&self) -> ProductListDto {
        ProductListDto {
            products: self.service.products().iter().map(ProductDto::from).collect(),
        }
    }

    /// Buys one product and answers the new balance and the granted copy.
    pub fn purchase(&self, user_id: &str, product_id: &str) -> AppResult<PurchaseDto> {
        self.service
            .purchase(user_id, product_id)
            .map(|purchase: Purchase| PurchaseDto {
                balance: purchase.balance,
                item_id: purchase.item_id.as_str().to_owned(),
            })
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type MarketHandle = Arc<MarketState>;

/// Builds the feature state from the ports it depends on.
///
/// Called once, from `app::state::mount`, after the wallet and the inventory
/// have been mounted.
pub fn state(wallet: Arc<dyn WalletPort>, inventory: Arc<dyn InventoryPort>) -> MarketState {
    MarketState::new(MarketService::new(wallet, inventory))
}

/// Builder contribution of this feature.
///
/// `market` adds no event listeners and no builder extensions: its commands are
/// aggregated in `app::ipc` and its state is mounted in `app::state`.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
