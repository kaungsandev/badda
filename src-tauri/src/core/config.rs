//! Application configuration contract.
//!
//! The current scaffold reads no configuration file: the database path is
//! derived from the Tauri application data directory and the window is
//! created with fixed defaults. When a configurable value is assigned, it is
//! loaded here and handed to features through `app::state`, never read from
//! inside a feature.
