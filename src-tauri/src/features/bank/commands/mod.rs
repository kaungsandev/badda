// Command modules stay public: `tauri::generate_handler!` resolves the hidden
// helper macros (`__cmd__<name>`, `__tauri_command_name_<name>`) in the module
// that *defines* the command, so `app::ipc` must name that module — a flat
// re-export of the function would not carry them.
pub mod borrow_loan;
pub mod deposit_regular;
pub mod get_overview;
pub mod open_fixed;
pub mod repay_loan;
pub mod withdraw_regular;
