use serde::{Deserialize, Serialize};

use crate::features::cafe::domain::{menu, MenuOption};

/// One selectable menu entry on the wire (ADR 0003).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuOptionDto {
    pub id: String,
    pub name: String,
    pub price: u64,
}

impl From<&MenuOption> for MenuOptionDto {
    fn from(option: &MenuOption) -> Self {
        Self {
            id: option.id.to_owned(),
            name: option.name.to_owned(),
            price: option.price,
        }
    }
}

/// Response of `cafe.get_menu`: the full component catalogue.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuDto {
    pub sizes: Vec<MenuOptionDto>,
    pub bases: Vec<MenuOptionDto>,
    pub temperatures: Vec<MenuOptionDto>,
    pub milks: Vec<MenuOptionDto>,
    pub flavours: Vec<MenuOptionDto>,
    pub extras: Vec<MenuOptionDto>,
    pub sugars: Vec<MenuOptionDto>,
}

impl MenuDto {
    /// The catalogue in the order the UI renders it.
    pub fn catalogue() -> Self {
        Self {
            sizes: menu::sizes().iter().map(MenuOptionDto::from).collect(),
            bases: menu::bases()
                .iter()
                .map(|base| MenuOptionDto::from(&base.option))
                .collect(),
            temperatures: menu::temperatures().iter().map(MenuOptionDto::from).collect(),
            milks: menu::milks().iter().map(MenuOptionDto::from).collect(),
            flavours: menu::flavours().iter().map(MenuOptionDto::from).collect(),
            extras: menu::extras().iter().map(MenuOptionDto::from).collect(),
            sugars: menu::sugars().iter().map(MenuOptionDto::from).collect(),
        }
    }
}
