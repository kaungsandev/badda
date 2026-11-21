//! Cafe drink base ids shared by more than one feature (ADR 0019).
//!
//! The kernel owns the identifiers only. The cafe keeps the display names,
//! prices, milk defaults and iced rules; the market references the same
//! constants to state what a brewing device can brew.
//!
//! A base id may live here only when two or more features read it (ADR 0019
//! rule 7). Sizes, temperatures, milks, flavours, extras, sugar and cafe
//! components stay in `features::cafe::domain::menu`.

pub const ID_BREW: &str = "brew";
pub const ID_BLACK_COFFEE: &str = "black_coffee";
pub const ID_ESPRESSO: &str = "espresso";
pub const ID_AMERICANO: &str = "americano";
pub const ID_CAPPUCCINO: &str = "cappuccino";
pub const ID_LATTE: &str = "latte";
pub const ID_MOCHA: &str = "mocha";
pub const ID_FLAT_WHITE: &str = "flat_white";
pub const ID_PICCOLO: &str = "piccolo";
pub const ID_COLD_BREW: &str = "cold_brew";
pub const ID_SIGNATURE_ICED_COFFEE: &str = "signature_iced_coffee";

/// Every base the cafe serves, in the order `features::cafe::domain::menu::BASES`
/// declares them (ADR 0019 rule 4).
pub const BASE_IDS: [&str; 11] = [
    ID_BREW,
    ID_BLACK_COFFEE,
    ID_ESPRESSO,
    ID_AMERICANO,
    ID_CAPPUCCINO,
    ID_LATTE,
    ID_MOCHA,
    ID_FLAT_WHITE,
    ID_PICCOLO,
    ID_COLD_BREW,
    ID_SIGNATURE_ICED_COFFEE,
];
