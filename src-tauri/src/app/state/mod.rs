use std::sync::Arc;

use tauri::Manager;

use crate::core::result::AppResult;
use crate::core::traits::AuthPort;
use crate::features::auth;

/// Mounts every feature's state behind its port from `core::traits`.
///
/// Runs inside the setup hook because the application data directory is only
/// resolvable once the application handle exists. Commands never see this
/// function: they receive the port as `State<'_, Arc<dyn AuthPort>>`.
pub fn mount(app: &tauri::App) -> AppResult<()> {
    let auth: Arc<dyn AuthPort> = Arc::new(auth::state(app.handle())?);

    app.manage(auth);

    Ok(())
}
