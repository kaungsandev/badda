use tauri::{Builder, Wry};

pub mod auth;
pub mod bank;
pub mod cafe;
pub mod inventory;
pub mod market;
pub mod skills;
pub mod wallet;
pub mod za;

/// Registry of every feature module (single edit point, structure doc §3).
///
/// `home` is not listed: it has no Rust code yet.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    bank::register(za::register(skills::register(market::register(
        inventory::register(wallet::register(cafe::register(auth::register(builder))))),
    )))
}
