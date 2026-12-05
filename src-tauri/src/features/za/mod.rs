pub mod commands;
mod domain;
pub mod dto;
mod infrastructure;
mod service;

use std::sync::Arc;

use tauri::{Builder, Wry};

use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use self::domain::{DiceBet, RandomSource};
use self::dto::{BlackjackStateDto, DiceResultDto};
use self::infrastructure::ThreadRandomSource;
use self::service::{BlackjackService, ZaService};

/// Backend state of `za` (ADR 0024, ADR 0026).
///
/// Dice is stateless; blackjack keeps one active or finished round per account
/// behind its own mutex.
pub struct ZaState {
    dice: ZaService,
    blackjack: BlackjackService,
}

impl ZaState {
    fn new(dice: ZaService, blackjack: BlackjackService) -> Self {
        Self { dice, blackjack }
    }

    /// Resolves one dice round and answers its wire shape.
    pub fn play_dice(
        &self,
        user_id: &str,
        above: u64,
        below: u64,
        equal: u64,
    ) -> AppResult<DiceResultDto> {
        let bet = DiceBet { above, below, equal };

        self.dice.play_dice(user_id, bet).map(|round| DiceResultDto {
            die_one: round.die_one,
            die_two: round.die_two,
            total: round.total,
            outcome: round.outcome.as_str().to_owned(),
            stake: round.stake,
            payout: round.payout,
            balance: round.balance,
        })
    }

    /// Debits the bet and deals one blackjack round.
    pub fn deal_blackjack(&self, user_id: &str, bet: u64) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .deal(user_id, bet)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }

    /// The current or last finished blackjack round, or an idle state.
    pub fn get_blackjack_state(&self, user_id: &str) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .get(user_id)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }

    /// Takes one more card for the active hand.
    pub fn hit_blackjack(&self, user_id: &str) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .hit(user_id)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }

    /// Stands on the active hand.
    pub fn stand_blackjack(&self, user_id: &str) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .stand(user_id)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }

    /// Doubles the active hand, takes one card and stands.
    pub fn double_blackjack(&self, user_id: &str) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .double(user_id)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }

    /// Splits the active same-rank pair into two hands.
    pub fn split_blackjack(&self, user_id: &str) -> AppResult<BlackjackStateDto> {
        self.blackjack
            .split(user_id)
            .map(|view| BlackjackStateDto::from_round(view.round.as_ref(), view.balance))
    }
}

/// The type `app::state` mounts and commands receive (ADR 0004).
pub type ZaHandle = Arc<ZaState>;

/// Builds feature state. Called once from `app::state::mount` after the wallet.
pub fn state(wallet: Arc<dyn WalletPort>) -> ZaState {
    let random: Arc<dyn RandomSource> = Arc::new(ThreadRandomSource::new());

    ZaState::new(
        ZaService::new(random.clone(), wallet.clone()),
        BlackjackService::new(random, wallet),
    )
}

/// Builder contribution. Commands are aggregated in `app::ipc`; the feature
/// adds no listeners and no builder extensions.
pub fn register(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}
