use super::menu::MenuOption;
use super::order::{Component, Order};

/// A waiting ticket taken by the player, with the steps completed so far.
#[derive(Debug, Clone)]
pub struct ActiveOrder {
    order: Order,
    chosen: Vec<(Component, MenuOption)>,
}

impl ActiveOrder {
    pub fn new(order: Order) -> Self {
        Self {
            order,
            chosen: Vec::with_capacity(Component::ORDER.len()),
        }
    }

    pub fn order(&self) -> &Order {
        &self.order
    }

    pub fn chosen(&self) -> &[(Component, MenuOption)] {
        &self.chosen
    }

    /// The next required step. Past the seventh component this is `Serve`.
    pub fn next_component(&self) -> Component {
        Component::ORDER
            .get(self.chosen.len())
            .copied()
            .unwrap_or(Component::Serve)
    }

    /// Records a component the player placed in the required step.
    pub fn push(&mut self, component: Component, option: MenuOption) {
        self.chosen.push((component, option));
    }
}
