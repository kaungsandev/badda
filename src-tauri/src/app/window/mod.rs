use tauri::{WebviewUrl, WebviewWindowBuilder};

use crate::core::error::AppError;
use crate::core::result::AppResult;

/// Label of the single application window. The capability manifest targets it
/// by name, so it is a constant rather than a literal at the call site.
pub const MAIN_WINDOW_LABEL: &str = "main";

/// Creates the window that hosts the UI.
///
/// The window is created here, not from `tauri.conf.json`, so window policy
/// stays in one place (structure doc §3). `inner_size` is the scaffold
/// default; it is the only size configured anywhere.
pub fn create(app: &tauri::App) -> AppResult<()> {
    WebviewWindowBuilder::new(app, MAIN_WINDOW_LABEL, WebviewUrl::App("index.html".into()))
        .title("badda")
        .inner_size(1280.0, 800.0)
        .build()
        .map_err(|error| {
            tracing::error!(%error, "main window could not be created");
            AppError::WindowUnavailable
        })?;

    Ok(())
}
