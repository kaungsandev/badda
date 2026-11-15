use tauri::{Builder, Wry};

pub mod auth;

/// Registry of every feature module (single edit point, structure doc §3).
///
/// `home` is not listed: it has no Rust code yet.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    auth::register(builder)
}
