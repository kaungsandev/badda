use tauri::ipc::Invoke;
use tauri::Wry;

use crate::features::auth::commands;
use crate::features::cafe::commands as cafe_commands;
use crate::features::inventory::commands as inventory_commands;
use crate::features::market::commands as market_commands;
use crate::features::skills::commands as skills_commands;
use crate::features::wallet::commands as wallet_commands;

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
        commands::sign_in::sign_in,
        cafe_commands::get_menu::get_menu,
        cafe_commands::start_shift::start_shift,
        cafe_commands::get_shift::get_shift,
        cafe_commands::accept_order::accept_order,
        cafe_commands::add_component::add_component,
        cafe_commands::abandon_shift::abandon_shift,
        wallet_commands::get_balance::get_balance,
        inventory_commands::list_items::list_items,
        market_commands::list_products::list_products,
        market_commands::purchase::purchase,
        skills_commands::list_skills::list_skills,
        skills_commands::learn_skill::learn_skill
    ]
}
