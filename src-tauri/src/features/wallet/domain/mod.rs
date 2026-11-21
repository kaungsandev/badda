//! Domain of the `wallet` feature (ADR 0015).
//!
//! Pure rules and the persistence trait: no `rusqlite`, no `tauri`, no
//! filesystem, no clock.

mod ports;
mod wallet;

pub use ports::WalletRepository;
pub use wallet::Wallet;
