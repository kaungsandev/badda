pub mod commands;
pub mod dto;
mod domain;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{AppHandle, Builder, Manager, Wry};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::{AuthPort, AuthenticatedUser};

use self::domain::User;
use self::infrastructure::{Argon2PasswordHasher, SqliteUserRepository, UserGameFolders};
use self::service::AuthService;

/// Backend state of the `auth` feature (structure doc §5.3).
///
/// Mounted by `app::state` as `Arc<dyn AuthPort>`; commands never hold this
/// type directly.
pub struct AuthState {
    service: AuthService,
}

impl AuthState {
    fn new(service: AuthService) -> Self {
        Self { service }
    }
}

impl AuthPort for AuthState {
    fn register(
        &self,
        username: &str,
        password: &str,
        timezone: &str,
    ) -> AppResult<AuthenticatedUser> {
        self.service
            .register(username, password, timezone)
            .map(to_authenticated_user)
    }

    fn sign_in(&self, username: &str, password: &str) -> AppResult<AuthenticatedUser> {
        self.service
            .sign_in(username, password)
            .map(to_authenticated_user)
    }

    fn timezone(&self, user_id: &str) -> AppResult<String> {
        self.service.timezone(user_id)
    }

    fn list_users(&self) -> AppResult<Vec<AuthenticatedUser>> {
        self.service
            .list_users()
            .map(|users| users.into_iter().map(to_authenticated_user).collect())
    }

    fn delete_user(&self, user_id: &str) -> AppResult<String> {
        self.service
            .delete_user(user_id)
            .map(|deleted_user_id| deleted_user_id.as_str().to_owned())
    }
}

fn to_authenticated_user(user: User) -> AuthenticatedUser {
    AuthenticatedUser {
        id: user.id().as_str().to_owned(),
        username: user.username().as_str().to_owned(),
        timezone: user.timezone().as_str().to_owned(),
    }
}

/// Builds the feature state from the application data directory (ADR 0007).
///
/// Opens `<app-data>/badda.sqlite3`, runs pending migrations, and wires the
/// SQLite repository, the Argon2id hasher and the per-account folder adapter.
/// Called once, from `app::state::mount`.
pub fn state(app: &AppHandle) -> AppResult<AuthState> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        tracing::error!(%error, "application data directory could not be resolved");
        AppError::StorageUnavailable
    })?;

    let connection = infrastructure::database::open(&app_data_dir)?;

    let service = AuthService::new(
        Arc::new(SqliteUserRepository::new(connection)),
        Arc::new(Argon2PasswordHasher::new()),
        Arc::new(UserGameFolders::new(&app_data_dir)),
    );

    Ok(AuthState::new(service))
}

/// Builder contribution of this feature.
///
/// `auth` adds no event listeners and no builder extensions: its commands are
/// aggregated in `app::ipc` and its state is mounted in `app::state`. This is
/// the single entry point `features::register` calls, and it stays the place
/// where feature-level builder configuration lands.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
