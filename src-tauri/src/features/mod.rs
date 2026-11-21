use tauri::{Builder, Wry};

pub mod auth;
pub mod cafe;
pub mod inventory;
pub mod market;
pub mod wallet;

/// Registry of every feature module (single edit point, structure doc §3).
///
/// `home` is not listed: it has no Rust code yet.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    market::register(inventory::register(wallet::register(cafe::register(
        auth::register(builder),
    ))))
}
