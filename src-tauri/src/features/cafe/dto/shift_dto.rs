use serde::{Deserialize, Serialize};

use crate::core::traits::CafeComponent;
use crate::features::cafe::domain::{ActiveOrder, Component, Shift};

/// Request of `cafe.start_shift`.
///
/// The UI supplies the signed-in account; the core keeps no session (ADR 0015).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartShiftRequestDto {
    pub user_id: String,
}

/// Request of `cafe.accept_order`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptOrderRequestDto {
    pub order_id: u32,
}

/// Request of `cafe.add_component`.
///
/// `option_id` is ignored for the closing `serve` step; the client sends an
/// empty string there.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddComponentRequestDto {
    pub component: ComponentDto,
    pub option_id: String,
}

/// The eight ordered build steps on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentDto {
    Size,
    Base,
    Temperature,
    Milk,
    Flavour,
    Extra,
    Sugar,
    Serve,
}

impl From<Component> for ComponentDto {
    fn from(component: Component) -> Self {
        match component {
            Component::Size => Self::Size,
            Component::Base => Self::Base,
            Component::Temperature => Self::Temperature,
            Component::Milk => Self::Milk,
            Component::Flavour => Self::Flavour,
            Component::Extra => Self::Extra,
            Component::Sugar => Self::Sugar,
            Component::Serve => Self::Serve,
        }
    }
}

impl From<ComponentDto> for CafeComponent {
    fn from(component: ComponentDto) -> Self {
        match component {
            ComponentDto::Size => Self::Size,
            ComponentDto::Base => Self::Base,
            ComponentDto::Temperature => Self::Temperature,
            ComponentDto::Milk => Self::Milk,
            ComponentDto::Flavour => Self::Flavour,
            ComponentDto::Extra => Self::Extra,
            ComponentDto::Sugar => Self::Sugar,
            ComponentDto::Serve => Self::Serve,
        }
    }
}

/// Whether the shift is still running or has closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShiftStatusDto {
    Running,
    Finished,
}

/// One waiting ticket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketDto {
    pub id: u32,
    pub label: String,
}

/// One component already placed on the active cup.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChosenComponentDto {
    pub component: ComponentDto,
    pub option_id: String,
}

/// The cup currently being built.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveTicketDto {
    pub id: u32,
    pub label: String,
    pub next_step: ComponentDto,
    pub chosen: Vec<ChosenComponentDto>,
}

/// Response of every cafe command that returns a shift.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftDto {
    pub status: ShiftStatusDto,
    pub remaining_seconds: u32,
    pub served: u32,
    pub target: u32,
    pub payout: u64,
    pub waiting: Vec<TicketDto>,
    pub active: Option<ActiveTicketDto>,
}

impl From<&Shift> for ShiftDto {
    fn from(shift: &Shift) -> Self {
        Self {
            status: if shift.is_finished() {
                ShiftStatusDto::Finished
            } else {
                ShiftStatusDto::Running
            },
            remaining_seconds: shift.remaining().as_secs() as u32,
            served: shift.served(),
            target: shift.target(),
            payout: shift.payout(),
            waiting: shift
                .waiting()
                .iter()
                .map(|order| TicketDto {
                    id: order.id().value(),
                    label: order.label().to_owned(),
                })
                .collect(),
            active: shift
                .active()
                .map(|active| ActiveTicketDto::from(active)),
        }
    }
}

impl From<&ActiveOrder> for ActiveTicketDto {
    fn from(active: &ActiveOrder) -> Self {
        Self {
            id: active.order().id().value(),
            label: active.order().label().to_owned(),
            next_step: active.next_component().into(),
            chosen: active
                .chosen()
                .iter()
                .map(|(component, option)| ChosenComponentDto {
                    component: (*component).into(),
                    option_id: option.id.to_owned(),
                })
                .collect(),
        }
    }
}
