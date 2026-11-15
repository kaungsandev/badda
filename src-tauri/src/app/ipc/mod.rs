use tauri::ipc::Invoke;
use tauri::Wry;

use crate::features::auth::commands;

/// The single invoke handler Tauri allows, aggregating one entry per command
/// of every feature.
///
/// Each entry names the **module that defines the command**, not a re-export:
/// `tauri::generate_handler!` looks for the hidden helper macros
/// (`__cmd__<name>` and `__tauri_command_name_<name>`) next to the function, so
/// a re-exported path resolves the command but not its helpers.
///
/// Adding a feature's command means adding its path here — the only place the
/// Rust side lists command functions.
pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::list_users::list_users,
        commands::delete_user::delete_user,
        commands::register_user::register_user,
        commands::sign_in::sign_in
    ]
}
