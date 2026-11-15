pub mod ipc;
pub mod state;
pub mod window;

use crate::core::result::AppResult;

/// Composition root of the Rust side.
///
/// Runs inside the Tauri setup hook, once the application handle (and with it
/// the platform paths) exists: mount feature state, then create the window.
pub fn build(app: &tauri::App) -> AppResult<()> {
    state::mount(app)?;
    window::create(app)?;
    Ok(())
}
