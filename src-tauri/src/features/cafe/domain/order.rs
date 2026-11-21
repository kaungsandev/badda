use crate::core::traits::CafeComponent;

use super::menu::{self, BaseOption, MenuOption};
use super::ports::RandomSource;

/// One fixed step of building a cup (ADR 0014).
///
/// `Serve` is the last step and carries no option of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Size,
    Base,
    Temperature,
    Milk,
    Flavour,
    Extra,
    Sugar,
    Serve,
}

impl Component {
    /// The order every cup is built in.
    pub const ORDER: [Self; 8] = [
        Self::Size,
        Self::Base,
        Self::Temperature,
        Self::Milk,
        Self::Flavour,
        Self::Extra,
        Self::Sugar,
        Self::Serve,
    ];
}

impl From<CafeComponent> for Component {
    fn from(component: CafeComponent) -> Self {
        match component {
            CafeComponent::Size => Self::Size,
            CafeComponent::Base => Self::Base,
            CafeComponent::Temperature => Self::Temperature,
            CafeComponent::Milk => Self::Milk,
            CafeComponent::Flavour => Self::Flavour,
            CafeComponent::Extra => Self::Extra,
            CafeComponent::Sugar => Self::Sugar,
            CafeComponent::Serve => Self::Serve,
        }
    }
}

/// Identity of one ticket. Unique inside a shift, never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderId(u32);

impl OrderId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u32 {
        self.0
    }
}

/// One customer order: the exact components to serve, its price and the line
/// the customer speaks.
#[derive(Debug, Clone)]
pub struct Order {
    id: OrderId,
    size: MenuOption,
    base: BaseOption,
    temperature: MenuOption,
    milk: MenuOption,
    flavour: MenuOption,
    extra: MenuOption,
    sugar: MenuOption,
    price: u64,
    label: String,
}

impl Order {
    /// Builds one order from the catalogue (ADR 0013).
    ///
    /// The generator follows the catalogue's composition rules: a milk-default
    /// drink never gets `no_milk`, `cold_brew` and `signature_iced_coffee` are
    /// always iced, and the fruit extras stay with the base they belong to.
    pub fn generate(rng: &dyn RandomSource, id: OrderId) -> Self {
        let base = pick(rng, menu::bases());
        let temperature = if base.always_iced {
            menu::iced()
        } else {
            pick(rng, menu::temperatures())
        };
        let size = pick(rng, menu::sizes());
        let milk = pick(rng, &allowed_milks(base));
        let flavour = pick(rng, menu::flavours());
        let extra = pick(rng, &allowed_extras(base.option.id));
        let sugar = pick(rng, menu::sugars());

        let price = base.option.price
            + size.price
            + temperature.price
            + milk.price
            + flavour.price
            + extra.price
            + sugar.price;

        let label = build_label(size, temperature, flavour, milk, base.option, extra, sugar);

        Self {
            id,
            size,
            base,
            temperature,
            milk,
            flavour,
            extra,
            sugar,
            price,
            label,
        }
    }

    pub fn id(&self) -> OrderId {
        self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn price(&self) -> u64 {
        self.price
    }

    /// The component this order expects for `component`, or `None` for
    /// `Serve`.
    pub fn option_for(&self, component: Component) -> Option<MenuOption> {
        match component {
            Component::Size => Some(self.size),
            Component::Base => Some(self.base.option),
            Component::Temperature => Some(self.temperature),
            Component::Milk => Some(self.milk),
            Component::Flavour => Some(self.flavour),
            Component::Extra => Some(self.extra),
            Component::Sugar => Some(self.sugar),
            Component::Serve => None,
        }
    }
}

/// Every catalogue slice is static and non-empty, and `RandomSource::index`
/// stays inside `0..options.len()`.
fn pick<T: Copy>(rng: &dyn RandomSource, options: &[T]) -> T {
    options[rng.index(options.len())]
}

fn allowed_milks(base: BaseOption) -> Vec<MenuOption> {
    menu::milks()
        .iter()
        .filter(|option| !(base.milk_default && option.id == menu::ID_NO_MILK))
        .copied()
        .collect()
}

fn allowed_extras(base_id: &str) -> Vec<MenuOption> {
    menu::extras()
        .iter()
        .filter(|option| {
            if option.id == "lemon" || option.id == "yuzu" {
                base_id == menu::ID_ESPRESSO
            } else if option.id == "orange" || option.id == "apple" {
                base_id == menu::ID_COLD_BREW
            } else {
                true
            }
        })
        .copied()
        .collect()
}

/// Size, iced, flavour, oat milk, base, then the spoken modifiers. A normal
/// sugar level is silent.
fn build_label(
    size: MenuOption,
    temperature: MenuOption,
    flavour: MenuOption,
    milk: MenuOption,
    base: MenuOption,
    extra: MenuOption,
    sugar: MenuOption,
) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(7);

    parts.push(size.name.to_owned());

    if temperature.id == menu::ID_ICED {
        parts.push("Iced".to_owned());
    }

    if !flavour.name.is_empty() {
        parts.push(flavour.name.to_owned());
    }

    if milk.id == menu::ID_OAT_MILK {
        parts.push("Oat Milk".to_owned());
    }

    parts.push(base.name.to_owned());

    let modifier = match (extra.name.is_empty(), sugar.id == menu::ID_NORMAL_SUGAR) {
        (false, false) => Some(format!(
            "with {} and {}",
            extra.name.to_lowercase(),
            sugar.name.to_lowercase()
        )),
        (false, true) => Some(format!("with {}", extra.name.to_lowercase())),
        (true, false) => Some(format!("with {}", sugar.name.to_lowercase())),
        (true, true) => None,
    };

    if let Some(modifier) = modifier {
        parts.push(modifier);
    }

    parts.join(" ")
}
