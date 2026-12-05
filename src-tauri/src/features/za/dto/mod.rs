mod blackjack_dto;
mod play_dice_dto;

pub use blackjack_dto::{
    BlackjackActionsDto, BlackjackCardDto, BlackjackDealerDto, BlackjackHandDto,
    BlackjackRequestDto, BlackjackStateDto, DealBlackjackRequestDto,
};
pub use play_dice_dto::{DiceBetRequestDto, DiceResultDto};
