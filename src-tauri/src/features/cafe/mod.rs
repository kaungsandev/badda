pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{Builder, Wry};

use crate::core::result::AppResult;
use crate::core::traits::{CafeComponent, CafePort, WalletPort};

use self::domain::Component;
use self::dto::{MenuDto, ShiftDto};
use self::infrastructure::ThreadRandomSource;
use self::service::CafeService;

/// Backend state of the `cafe` feature (ADR 0004).
///
/// Mounted by `app::state` as `CafeHandle`; commands never hold the service.
pub struct CafeState {
    service: CafeService,
}

impl CafeState {
    fn new(service: CafeService) -> Self {
        Self { service }
    }
}

impl CafePort for CafeState {
    type Menu = MenuDto;
    type Shift = ShiftDto;

    fn menu(&self) -> Self::Menu {
        MenuDto::catalogue()
    }

    fn start_shift(&self, user_id: &str) -> AppResult<Self::Shift> {
        self.service
            .start_shift(user_id)
            .map(|shift| ShiftDto::from(&shift))
    }

    fn get_shift(&self) -> AppResult<Option<Self::Shift>> {
        Ok(self
            .service
            .get_shift()
            .map(|shift| ShiftDto::from(&shift)))
    }

    fn accept_order(&self, order_id: u32) -> AppResult<Self::Shift> {
        self.service
            .accept_order(order_id)
            .map(|shift| ShiftDto::from(&shift))
    }

    fn add_component(
        &self,
        component: CafeComponent,
        option_id: &str,
    ) -> AppResult<Self::Shift> {
        self.service
            .add_component(Component::from(component), option_id)
            .map(|shift| ShiftDto::from(&shift))
    }

    fn abandon_shift(&self) -> AppResult<Self::Shift> {
        self.service
            .abandon_shift()
            .map(|shift| ShiftDto::from(&shift))
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type CafeHandle = Arc<dyn CafePort<Menu = MenuDto, Shift = ShiftDto>>;

/// Builds the feature state. Called once, from `app::state::mount`, with the
/// wallet the shift pays into (ADR 0015).
pub fn state(wallet: Arc<dyn WalletPort>) -> CafeState {
    CafeState::new(CafeService::new(
        Arc::new(ThreadRandomSource::new()),
        wallet,
    ))
}

/// Builder contribution of this feature.
///
/// `cafe` adds no event listeners and no builder extensions: its commands are
/// aggregated in `app::ipc` and its state is mounted in `app::state`.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
