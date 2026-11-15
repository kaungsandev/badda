// Command modules stay public: `tauri::generate_handler!` resolves the hidden
// helper macros (`__cmd__<name>`, `__tauri_command_name_<name>`) in the module
// that *defines* the command, so `app::ipc` must name that module — a flat
// re-export of the function would not carry them.
pub mod list_users;
pub mod delete_user;
pub mod register_user;
pub mod sign_in;
