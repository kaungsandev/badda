pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{AppHandle, Builder, Manager, Wry};

use crate::core::error::AppError;
use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;
use crate::core::traits::InventoryPort;

use self::domain::OwnedItem;
use self::infrastructure::SqliteInventoryRepository;
use self::service::InventoryService;

/// Backend state of the `inventory` feature (ADR 0018).
///
/// Mounted by `app::state` as `InventoryHandle`. The market grants through
/// `core::traits::InventoryPort`; commands read through the concrete state.
pub struct InventoryState {
    service: InventoryService,
}

impl InventoryState {
    fn new(service: InventoryService) -> Self {
        Self { service }
    }

    /// Every copy the account owns, newest first.
    pub(crate) fn list_items(&self, user_id: &str) -> AppResult<Vec<OwnedItem>> {
        self.service.list_items(user_id)
    }
}

impl InventoryPort for InventoryState {
    fn grant(
        &self,
        user_id: &str,
        product_id: &str,
        lifespan_cups: u64,
    ) -> AppResult<OwnedItemId> {
        self.service.grant(user_id, product_id, lifespan_cups)
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type InventoryHandle = Arc<InventoryState>;

/// Builds the feature state from the application data directory.
///
/// Opens `<app-data>/badda.sqlite3`, ensures the inventory table exists and
/// wires the SQLite repository. Called once, from `app::state::mount`, after
/// `auth` has opened the same file.
pub fn state(app: &AppHandle) -> AppResult<InventoryState> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        tracing::error!(%error, "application data directory could not be resolved");
        AppError::StorageUnavailable
    })?;

    let connection = infrastructure::open(&app_data_dir)?;
    let service = InventoryService::new(Arc::new(SqliteInventoryRepository::new(connection)));

    Ok(InventoryState::new(service))
}

/// Builder contribution of this feature.
///
/// `inventory` adds no event listeners and no builder extensions: its command
/// is aggregated in `app::ipc` and its state is mounted in `app::state`.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
