pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{AppHandle, Builder, Manager, Wry};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use self::infrastructure::SqliteSkillRepository;
use self::service::{SkillService, SkillView};

/// Backend state of the `skills` feature.
///
/// Mounted by `app::state` as `SkillsHandle`. Commands reach it through Tauri
/// state; no other feature imports this module.
pub struct SkillState {
    service: SkillService,
}

impl SkillState {
    fn new(service: SkillService) -> Self {
        Self { service }
    }

    pub fn list(&self, user_id: &str) -> AppResult<Vec<SkillView>> {
        self.service.list(user_id)
    }

    pub fn learn(&self, user_id: &str, skill_id: &str) -> AppResult<SkillView> {
        self.service.learn(user_id, skill_id)
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type SkillsHandle = Arc<SkillState>;

/// Builds the feature state from the application data directory.
///
/// Opens `<app-data>/badda.sqlite3`, ensures the skill-progress table exists and
/// wires the SQLite repository and the wallet port. Called once, after `auth`
/// has created the `users` table and `wallet` has mounted its port.
pub fn state(app: &AppHandle, wallet: Arc<dyn WalletPort>) -> AppResult<SkillState> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        tracing::error!(%error, "application data directory could not be resolved");
        AppError::StorageUnavailable
    })?;

    let connection = infrastructure::database::open(&app_data_dir)?;
    let repository = Arc::new(SqliteSkillRepository::new(connection));
    let service = SkillService::new(repository, wallet);

    Ok(SkillState::new(service))
}

/// Builder contribution of this feature.
///
/// Commands are aggregated in `app::ipc` and state is mounted in `app::state`;
/// the skills feature adds no builder extension.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
