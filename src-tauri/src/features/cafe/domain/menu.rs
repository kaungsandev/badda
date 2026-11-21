//! Static cafe catalogue.
//!
//! Every option is a value: the catalogue never changes at runtime and is never
//! read from storage. Prices are whole game units. The ids are the contract
//! between a generated order, the wire DTO and the UI.

/// One selectable component of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuOption {
    pub id: &'static str,
    pub name: &'static str,
    pub price: u64,
}

/// One base drink: its price and the two generation rules that depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseOption {
    pub option: MenuOption,
    /// Whether the drink normally contains milk. When true, `no_milk` is not
    /// generated for it.
    pub milk_default: bool,
    /// Whether the temperature is forced to iced.
    pub always_iced: bool,
}

/// Ids the rules depend on. The catalogue below uses the same strings.
///
/// The base ids come from the kernel because the market reads them too
/// (ADR 0019); every other id belongs to the cafe alone.
pub use crate::core::menu::{
    ID_AMERICANO, ID_BLACK_COFFEE, ID_BREW, ID_CAPPUCCINO, ID_COLD_BREW, ID_ESPRESSO,
    ID_FLAT_WHITE, ID_LATTE, ID_MOCHA, ID_PICCOLO, ID_SIGNATURE_ICED_COFFEE,
};

pub const ID_HOT: &str = "hot";
pub const ID_ICED: &str = "iced";
pub const ID_OAT_MILK: &str = "oat";
pub const ID_NO_MILK: &str = "no_milk";
pub const ID_NONE: &str = "none";
pub const ID_NORMAL_SUGAR: &str = "normal";

pub static SIZES: [MenuOption; 3] = [
    MenuOption {
        id: "medium",
        name: "Medium",
        price: 0,
    },
    MenuOption {
        id: "large",
        name: "Large",
        price: 2_000,
    },
    MenuOption {
        id: "extra_large",
        name: "Extra Large",
        price: 5_000,
    },
];

pub const HOT: MenuOption = MenuOption {
    id: ID_HOT,
    name: "Hot",
    price: 0,
};

pub const ICED: MenuOption = MenuOption {
    id: ID_ICED,
    name: "Iced",
    price: 500,
};

pub static TEMPERATURES: [MenuOption; 2] = [HOT, ICED];

pub static BASES: [BaseOption; 11] = [
    BaseOption {
        option: MenuOption {
            id: ID_BREW,
            name: "Brew Coffee",
            price: 5_000,
        },
        milk_default: false,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_BLACK_COFFEE,
            name: "Black Coffee",
            price: 5_000,
        },
        milk_default: false,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_ESPRESSO,
            name: "Espresso",
            price: 6_800,
        },
        milk_default: false,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_AMERICANO,
            name: "Americano",
            price: 6_000,
        },
        milk_default: false,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_CAPPUCCINO,
            name: "Cappuccino",
            price: 7_000,
        },
        milk_default: true,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_LATTE,
            name: "Café Latte",
            price: 7_000,
        },
        milk_default: true,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_MOCHA,
            name: "Café Mocha",
            price: 7_500,
        },
        milk_default: true,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_FLAT_WHITE,
            name: "Flat White",
            price: 10_800,
        },
        milk_default: true,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_PICCOLO,
            name: "Piccolo Latte",
            price: 7_800,
        },
        milk_default: true,
        always_iced: false,
    },
    BaseOption {
        option: MenuOption {
            id: ID_COLD_BREW,
            name: "Cold Brew",
            price: 9_800,
        },
        milk_default: false,
        always_iced: true,
    },
    BaseOption {
        option: MenuOption {
            id: ID_SIGNATURE_ICED_COFFEE,
            name: "Signature Iced Coffee",
            price: 10_800,
        },
        milk_default: false,
        always_iced: true,
    },
];

pub static MILKS: [MenuOption; 3] = [
    MenuOption {
        id: "regular",
        name: "Regular Milk",
        price: 0,
    },
    MenuOption {
        id: ID_OAT_MILK,
        name: "Oat Milk",
        price: 20_000,
    },
    MenuOption {
        id: ID_NO_MILK,
        name: "No Milk",
        price: 0,
    },
];

pub static FLAVOURS: [MenuOption; 7] = [
    MenuOption {
        id: ID_NONE,
        name: "",
        price: 0,
    },
    MenuOption {
        id: "caramel",
        name: "Caramel",
        price: 3_800,
    },
    MenuOption {
        id: "vanilla",
        name: "Vanilla",
        price: 3_800,
    },
    MenuOption {
        id: "white_chocolate",
        name: "White Chocolate",
        price: 3_300,
    },
    MenuOption {
        id: "mocha_caramel",
        name: "Mocha Caramel",
        price: 3_300,
    },
    MenuOption {
        id: "irish_nut_creme",
        name: "Irish Nut Crème",
        price: 3_800,
    },
    MenuOption {
        id: "chocolate_macadamia",
        name: "Chocolate Macadamia Nut",
        price: 3_800,
    },
];

pub static EXTRAS: [MenuOption; 7] = [
    MenuOption {
        id: ID_NONE,
        name: "",
        price: 0,
    },
    MenuOption {
        id: "extra_shot",
        name: "Extra Shot",
        price: 1_000,
    },
    MenuOption {
        id: "extra_foam",
        name: "Extra Foam",
        price: 500,
    },
    MenuOption {
        id: "lemon",
        name: "Lemon",
        price: 5_000,
    },
    MenuOption {
        id: "yuzu",
        name: "Yuzu",
        price: 5_000,
    },
    MenuOption {
        id: "orange",
        name: "Orange",
        price: 2_000,
    },
    MenuOption {
        id: "apple",
        name: "Apple",
        price: 2_000,
    },
];

pub static SUGARS: [MenuOption; 3] = [
    MenuOption {
        id: ID_NORMAL_SUGAR,
        name: "Normal",
        price: 0,
    },
    MenuOption {
        id: "less",
        name: "Less Sugar",
        price: 0,
    },
    MenuOption {
        id: ID_NONE,
        name: "No Sugar",
        price: 0,
    },
];

pub fn sizes() -> &'static [MenuOption] {
    &SIZES
}

pub fn bases() -> &'static [BaseOption] {
    &BASES
}

pub fn temperatures() -> &'static [MenuOption] {
    &TEMPERATURES
}

pub fn milks() -> &'static [MenuOption] {
    &MILKS
}

pub fn flavours() -> &'static [MenuOption] {
    &FLAVOURS
}

pub fn extras() -> &'static [MenuOption] {
    &EXTRAS
}

pub fn sugars() -> &'static [MenuOption] {
    &SUGARS
}

/// The forced temperature of `cold_brew` and `signature_iced_coffee`.
pub fn iced() -> MenuOption {
    ICED
}
