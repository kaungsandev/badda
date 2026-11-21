// Command modules stay public: `tauri::generate_handler!` resolves the hidden
// helper macros (`__cmd__<name>`, `__tauri_command_name_<name>`) in the module
// that *defines* the command, so `app::ipc` must name that module — a flat
// re-export of the function would not carry them.
pub mod abandon_shift;
pub mod accept_order;
pub mod add_component;
pub mod get_menu;
pub mod get_shift;
pub mod start_shift;
