use serde::{Deserialize, Serialize};

use crate::features::za::domain::{
    BlackjackActions, BlackjackHand, BlackjackPhase, BlackjackRound, Card,
};

/// Request of `za.deal_blackjack` (ADR 0026).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DealBlackjackRequestDto {
    pub user_id: String,
    pub bet: u64,
}

/// Request of the remaining blackjack commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackRequestDto {
    pub user_id: String,
}

/// One card on the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackCardDto {
    pub rank: String,
    pub suit: String,
}

impl From<&Card> for BlackjackCardDto {
    fn from(card: &Card) -> Self {
        Self {
            rank: card.rank.as_str().to_owned(),
            suit: card.suit.as_str().to_owned(),
        }
    }
}

/// One player hand on the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackHandDto {
    pub cards: Vec<BlackjackCardDto>,
    pub total: u16,
    pub soft: bool,
    pub bet: u64,
    pub is_split: bool,
    pub is_doubled: bool,
    pub status: String,
    pub outcome: Option<String>,
    pub payout: u64,
}

impl From<&BlackjackHand> for BlackjackHandDto {
    fn from(hand: &BlackjackHand) -> Self {
        Self {
            cards: hand.cards.iter().map(BlackjackCardDto::from).collect(),
            total: hand.total(),
            soft: hand.is_soft(),
            bet: hand.bet,
            is_split: hand.is_split,
            is_doubled: hand.is_doubled,
            status: hand.status.as_str().to_owned(),
            outcome: hand.outcome.map(|outcome| outcome.as_str().to_owned()),
            payout: hand.payout,
        }
    }
}

/// The dealer's visible hand. The hole card is absent while `hidden` is true.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackDealerDto {
    pub cards: Vec<BlackjackCardDto>,
    pub total: u16,
    pub hidden: bool,
}

impl BlackjackDealerDto {
    fn from_round(round: &BlackjackRound) -> Self {
        let revealed = round.phase() == BlackjackPhase::Finished;
        let dealer = round.dealer();

        let cards = if revealed {
            dealer.cards.iter().map(BlackjackCardDto::from).collect()
        } else {
            dealer
                .cards
                .iter()
                .take(1)
                .map(BlackjackCardDto::from)
                .collect()
        };

        let total = if revealed {
            dealer.total()
        } else {
            dealer
                .cards
                .first()
                .map(|card| {
                    if card.rank.is_ace() {
                        11
                    } else {
                        u16::from(card.rank.value())
                    }
                })
                .unwrap_or(0)
        };

        Self {
            cards,
            total,
            hidden: !revealed,
        }
    }
}

/// Which actions the core currently allows on the active hand.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackActionsDto {
    pub hit: bool,
    pub stand: bool,
    pub double: bool,
    pub split: bool,
}

impl From<BlackjackActions> for BlackjackActionsDto {
    fn from(actions: BlackjackActions) -> Self {
        Self {
            hit: actions.hit,
            stand: actions.stand,
            double: actions.double,
            split: actions.split,
        }
    }
}

/// Response of every blackjack command (ADR 0026).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackjackStateDto {
    pub phase: String,
    pub active_hand: Option<u32>,
    pub bet: u64,
    pub hands: Vec<BlackjackHandDto>,
    pub dealer: BlackjackDealerDto,
    pub actions: BlackjackActionsDto,
    pub balance: u64,
    pub payout: u64,
    pub net: i64,
}

impl BlackjackStateDto {
    pub(crate) fn from_round(round: Option<&BlackjackRound>, balance: u64) -> Self {
        let Some(round) = round else {
            return Self {
                phase: "idle".to_owned(),
                active_hand: None,
                bet: 0,
                hands: Vec::new(),
                dealer: BlackjackDealerDto {
                    cards: Vec::new(),
                    total: 0,
                    hidden: false,
                },
                actions: BlackjackActionsDto::default(),
                balance,
                payout: 0,
                net: 0,
            };
        };

        Self {
            phase: round.phase().as_str().to_owned(),
            active_hand: round.active_hand().map(|index| index as u32),
            bet: round.total_staked(),
            hands: round.player_hands().iter().map(BlackjackHandDto::from).collect(),
            dealer: BlackjackDealerDto::from_round(round),
            actions: BlackjackActionsDto::from(round.available_actions(balance)),
            balance,
            payout: round.payout(),
            net: net(round.total_staked(), round.payout()),
        }
    }
}

fn net(staked: u64, payout: u64) -> i64 {
    let net = i128::from(payout) - i128::from(staked);

    net.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64
}
