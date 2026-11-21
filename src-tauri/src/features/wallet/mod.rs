pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{AppHandle, Builder, Emitter, Manager, Wry};

use crate::core::error::AppError;
use crate::core::events::{WalletBalanceChanged, WALLET_BALANCE_CHANGED_EVENT};
use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use self::infrastructure::SqliteWalletRepository;
use self::service::WalletService;

/// Backend state of the `wallet` feature (ADR 0015, ADR 0016).
///
/// Mounted by `app::state` as `WalletHandle`; the cafe reaches it through
/// `core::traits::WalletPort`, never by importing this module.
pub struct WalletState {
    service: WalletService,
    app: AppHandle,
}

impl WalletState {
    fn new(service: WalletService, app: AppHandle) -> Self {
        Self { service, app }
    }
}

impl WalletPort for WalletState {
    fn balance(&self, user_id: &str) -> AppResult<u64> {
        self.service.balance(user_id)
    }

    fn credit(&self, user_id: &str, amount: u64) -> AppResult<u64> {
        let balance = self.service.credit(user_id, amount)?;

        self.emit_balance(user_id, balance);

        Ok(balance)
    }

    fn spend(&self, user_id: &str, amount: u64) -> AppResult<u64> {
        // A zero debit writes nothing and emits nothing (ADR 0016 rule 2).
        if amount == 0 {
            return self.service.balance(user_id);
        }

        let balance = self.service.spend(user_id, amount)?;

        self.emit_balance(user_id, balance);

        Ok(balance)
    }
}

impl WalletState {
    /// Pushes the new balance after a committed write (ADR 0015 rule 10,
    /// ADR 0016 rule 9).
    ///
    /// The write is committed; a failed push only means the sidebar waits for
    /// its next read. It never rolls the balance back.
    fn emit_balance(&self, user_id: &str, balance: u64) {
        let payload = WalletBalanceChanged {
            user_id: user_id.to_owned(),
            balance,
        };

        if let Err(error) = self.app.emit(WALLET_BALANCE_CHANGED_EVENT, payload) {
            tracing::error!(%error, "wallet balance event could not be emitted");
        }
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type WalletHandle = Arc<dyn WalletPort>;

/// Builds the feature state from the application data directory.
///
/// Opens `<app-data>/badda.sqlite3`, ensures the wallet table exists and wires
/// the SQLite repository. Called once, from `app::state::mount`, after `auth`
/// has opened the same file.
pub fn state(app: &AppHandle) -> AppResult<WalletState> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        tracing::error!(%error, "application data directory could not be resolved");
        AppError::StorageUnavailable
    })?;

    let connection = infrastructure::database::open(&app_data_dir)?;
    let service = WalletService::new(Arc::new(SqliteWalletRepository::new(connection)));

    Ok(WalletState::new(service, app.clone()))
}

/// Builder contribution of this feature.
///
/// `wallet` adds no event listeners and no builder extensions: its command is
/// aggregated in `app::ipc` and its state is mounted in `app::state`.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
