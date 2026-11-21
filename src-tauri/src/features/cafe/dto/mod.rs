mod menu_dto;
mod shift_dto;

pub use menu_dto::{MenuDto, MenuOptionDto};
pub use shift_dto::{
    AcceptOrderRequestDto, ActiveTicketDto, AddComponentRequestDto, ChosenComponentDto,
    ComponentDto, ShiftDto, ShiftStatusDto, StartShiftRequestDto, TicketDto,
};
