pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{AppHandle, Builder, Manager, Wry};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::{AuthPort, WalletPort};

use self::dto::BankOverviewDto;
use self::infrastructure::{SqliteBankRepository, SystemClock};
use self::service::BankService;

/// Backend state of the `bank` feature (ADR 0025).
///
/// Mounted by `app::state` as `BankHandle`. The bank owns its three tables and
/// reaches money through `WalletPort` and the account timezone through
/// `AuthPort`, never by importing those feature modules.
pub struct BankState {
    service: BankService,
}

impl BankState {
    fn new(service: BankService) -> Self {
        Self { service }
    }

    pub fn overview(&self, user_id: &str) -> AppResult<BankOverviewDto> {
        self.service.overview(user_id).map(BankOverviewDto::from)
    }

    pub fn deposit_regular(&self, user_id: &str, amount: u64) -> AppResult<BankOverviewDto> {
        self.service
            .deposit_regular(user_id, amount)
            .map(BankOverviewDto::from)
    }

    pub fn withdraw_regular(&self, user_id: &str, amount: u64) -> AppResult<BankOverviewDto> {
        self.service
            .withdraw_regular(user_id, amount)
            .map(BankOverviewDto::from)
    }

    pub fn open_fixed(
        &self,
        user_id: &str,
        plan_id: &str,
        amount: u64,
    ) -> AppResult<BankOverviewDto> {
        self.service
            .open_fixed(user_id, plan_id, amount)
            .map(BankOverviewDto::from)
    }

    pub fn borrow_loan(&self, user_id: &str, amount: u64) -> AppResult<BankOverviewDto> {
        self.service
            .borrow_loan(user_id, amount)
            .map(BankOverviewDto::from)
    }

    pub fn repay_loan(&self, user_id: &str, amount: u64) -> AppResult<BankOverviewDto> {
        self.service
            .repay_loan(user_id, amount)
            .map(BankOverviewDto::from)
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type BankHandle = Arc<BankState>;

/// Builds feature state from the application data directory.
///
/// Opens `<app-data>/badda.sqlite3`, ensures the bank tables exist and wires the
/// SQLite repository, the system clock, the wallet port and the auth port.
/// Called once from `app::state::mount`, after `auth` and `wallet`.
pub fn state(
    app: &AppHandle,
    wallet: Arc<dyn WalletPort>,
    auth: Arc<dyn AuthPort>,
) -> AppResult<BankState> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        tracing::error!(%error, "application data directory could not be resolved");
        AppError::StorageUnavailable
    })?;

    let connection = infrastructure::database::open(&app_data_dir)?;

    let service = BankService::new(
        Arc::new(SqliteBankRepository::new(connection)),
        wallet,
        auth,
        Arc::new(SystemClock::new()),
    );

    Ok(BankState::new(service))
}

/// Builder contribution. Commands are aggregated in `app::ipc`; the feature
/// adds no listeners and no builder extensions.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
