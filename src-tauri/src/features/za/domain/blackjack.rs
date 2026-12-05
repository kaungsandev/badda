use crate::core::error::AppError;
use crate::core::result::AppResult;

use super::cards::{shuffled_deck, Card};
use super::ports::RandomSource;

/// The most hands one round may hold after splitting (ADR 0026).
pub const MAX_HANDS: usize = 4;

/// What the player may still do with one hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlackjackHandStatus {
    Active,
    Standing,
    Busted,
    Blackjack,
    Resolved,
}

impl BlackjackHandStatus {
    /// Stable string used on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Standing => "standing",
            Self::Busted => "busted",
            Self::Blackjack => "blackjack",
            Self::Resolved => "resolved",
        }
    }
}

/// A settled hand's result against the dealer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlackjackOutcome {
    Win,
    Lose,
    Push,
    Blackjack,
}

impl BlackjackOutcome {
    /// Stable string used on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Win => "win",
            Self::Lose => "lose",
            Self::Push => "push",
            Self::Blackjack => "blackjack",
        }
    }
}

/// One hand of cards with its own stake and play state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlackjackHand {
    pub cards: Vec<Card>,
    pub bet: u64,
    pub is_split: bool,
    pub is_doubled: bool,
    pub status: BlackjackHandStatus,
    pub outcome: Option<BlackjackOutcome>,
    pub payout: u64,
}

impl BlackjackHand {
    fn new(cards: Vec<Card>, bet: u64, is_split: bool) -> Self {
        Self {
            cards,
            bet,
            is_split,
            is_doubled: false,
            status: BlackjackHandStatus::Active,
            outcome: None,
            payout: 0,
        }
    }

    fn dealer(cards: Vec<Card>) -> Self {
        Self {
            cards,
            bet: 0,
            is_split: false,
            is_doubled: false,
            status: BlackjackHandStatus::Standing,
            outcome: None,
            payout: 0,
        }
    }

    /// The best total at or below 21 when an Ace can be counted low.
    pub fn total(&self) -> u16 {
        let mut total = 0u16;
        let mut aces_counted_high = 0u16;

        for card in &self.cards {
            if card.rank.is_ace() {
                total += 11;
                aces_counted_high += 1;
            } else {
                total += u16::from(card.rank.value());
            }
        }

        while total > 21 && aces_counted_high > 0 {
            total -= 10;
            aces_counted_high -= 1;
        }

        total
    }

    /// Whether an Ace is still counted as 11 in the current total.
    pub fn is_soft(&self) -> bool {
        let mut total = 0u16;
        let mut aces_counted_high = 0u16;

        for card in &self.cards {
            if card.rank.is_ace() {
                total += 11;
                aces_counted_high += 1;
            } else {
                total += u16::from(card.rank.value());
            }
        }

        while total > 21 && aces_counted_high > 0 {
            total -= 10;
            aces_counted_high -= 1;
        }

        aces_counted_high > 0 && total <= 21
    }

    /// An initial two-card 21 that was not created by a split.
    pub fn is_blackjack(&self) -> bool {
        !self.is_split && self.cards.len() == 2 && self.total() == 21
    }

    pub fn is_busted(&self) -> bool {
        self.total() > 21
    }

    pub fn can_hit(&self) -> bool {
        self.status == BlackjackHandStatus::Active
    }

    pub fn can_stand(&self) -> bool {
        self.status == BlackjackHandStatus::Active
    }

    pub fn can_double(&self) -> bool {
        self.status == BlackjackHandStatus::Active && self.cards.len() == 2
    }

    /// Same-rank pairs only; a split ace is resolved and never re-split.
    pub fn can_split(&self) -> bool {
        self.status == BlackjackHandStatus::Active
            && self.cards.len() == 2
            && self.cards[0].rank == self.cards[1].rank
            && !(self.is_split && self.cards[0].rank.is_ace())
    }
}

/// The two states of a round: the player acts, or everything is settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlackjackPhase {
    PlayerTurn,
    Finished,
}

impl BlackjackPhase {
    /// Stable string used on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PlayerTurn => "player",
            Self::Finished => "finished",
        }
    }
}

/// Which actions the core currently allows on the active hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlackjackActions {
    pub hit: bool,
    pub stand: bool,
    pub double: bool,
    pub split: bool,
}

/// One blackjack round, kept in memory for a single account (ADR 0026).
#[derive(Debug, Clone)]
pub struct BlackjackRound {
    deck: Vec<Card>,
    player_hands: Vec<BlackjackHand>,
    dealer: BlackjackHand,
    active_hand: Option<usize>,
    phase: BlackjackPhase,
    payout: u64,
}

impl BlackjackRound {
    /// Deals one fresh round: two cards to the player and two to the dealer.
    ///
    /// A dealer natural on a peekable up card and a player natural settle the
    /// round before any player action.
    pub fn deal(random: &dyn RandomSource, bet: u64) -> AppResult<Self> {
        let mut deck = shuffled_deck(random);

        let player = BlackjackHand::new(
            vec![draw_from(&mut deck)?, draw_from(&mut deck)?],
            bet,
            false,
        );
        let dealer = BlackjackHand::dealer(vec![draw_from(&mut deck)?, draw_from(&mut deck)?]);

        let mut round = Self {
            deck,
            player_hands: vec![player],
            dealer,
            active_hand: None,
            phase: BlackjackPhase::PlayerTurn,
            payout: 0,
        };

        round.open()?;

        Ok(round)
    }

    pub fn player_hands(&self) -> &[BlackjackHand] {
        &self.player_hands
    }

    pub fn dealer(&self) -> &BlackjackHand {
        &self.dealer
    }

    pub fn active_hand(&self) -> Option<usize> {
        self.active_hand
    }

    pub fn phase(&self) -> BlackjackPhase {
        self.phase
    }

    pub fn total_staked(&self) -> u64 {
        self.player_hands
            .iter()
            .fold(0u64, |total, hand| total.saturating_add(hand.bet))
    }

    pub fn payout(&self) -> u64 {
        self.payout
    }

    pub fn is_finished(&self) -> bool {
        self.phase == BlackjackPhase::Finished
    }

    /// The actions available for the active hand at the current balance.
    pub fn available_actions(&self, balance: u64) -> BlackjackActions {
        if self.phase != BlackjackPhase::PlayerTurn {
            return BlackjackActions::default();
        }

        let Some(index) = self.active_hand else {
            return BlackjackActions::default();
        };

        let hand = &self.player_hands[index];

        BlackjackActions {
            hit: hand.can_hit(),
            stand: hand.can_stand(),
            double: hand.can_double() && balance >= hand.bet,
            split: hand.can_split() && self.player_hands.len() < MAX_HANDS && balance >= hand.bet,
        }
    }

    /// The extra stake a split would take, or the reason it is unavailable.
    pub fn split_cost(&self) -> AppResult<u64> {
        let index = self.active_index()?;
        let hand = &self.player_hands[index];

        if !hand.can_split() || self.player_hands.len() >= MAX_HANDS {
            return Err(AppError::ZaActionNotAllowed);
        }

        Ok(hand.bet)
    }

    /// The extra stake a double would take, or the reason it is unavailable.
    pub fn double_cost(&self) -> AppResult<u64> {
        let index = self.active_index()?;
        let hand = &self.player_hands[index];

        if !hand.can_double() {
            return Err(AppError::ZaActionNotAllowed);
        }

        Ok(hand.bet)
    }

    /// Takes one more card for the active hand.
    pub fn hit(&mut self) -> AppResult<()> {
        let index = self.active_index()?;

        if !self.player_hands[index].can_hit() {
            return Err(AppError::ZaActionNotAllowed);
        }

        let card = self.draw()?;
        self.player_hands[index].cards.push(card);

        if self.player_hands[index].is_busted() {
            self.player_hands[index].status = BlackjackHandStatus::Busted;
            self.advance()?;
        }

        Ok(())
    }

    /// Ends the active hand and moves to the next hand or the dealer.
    pub fn stand(&mut self) -> AppResult<()> {
        let index = self.active_index()?;

        if !self.player_hands[index].can_stand() {
            return Err(AppError::ZaActionNotAllowed);
        }

        self.player_hands[index].status = BlackjackHandStatus::Standing;
        self.advance()
    }

    /// Doubles the active hand's stake, takes exactly one card, then stands.
    ///
    /// The caller has already spent the extra stake through `WalletPort`.
    pub fn double(&mut self) -> AppResult<()> {
        let index = self.active_index()?;

        if !self.player_hands[index].can_double() {
            return Err(AppError::ZaActionNotAllowed);
        }

        let card = self.draw()?;
        self.player_hands[index].bet = self.player_hands[index].bet.saturating_mul(2);
        self.player_hands[index].is_doubled = true;
        self.player_hands[index].cards.push(card);

        if self.player_hands[index].is_busted() {
            self.player_hands[index].status = BlackjackHandStatus::Busted;
        } else {
            self.player_hands[index].status = BlackjackHandStatus::Standing;
        }

        self.advance()
    }

    /// Splits the active same-rank pair into two hands.
    ///
    /// The caller has already spent the extra stake through `WalletPort`. A
    /// split ace pair receives one card per hand and is resolved immediately.
    pub fn split(&mut self) -> AppResult<()> {
        let index = self.active_index()?;

        if !self.player_hands[index].can_split() || self.player_hands.len() >= MAX_HANDS {
            return Err(AppError::ZaActionNotAllowed);
        }

        let (first, second, bet, is_ace) = {
            let hand = &self.player_hands[index];
            (
                hand.cards[0],
                hand.cards[1],
                hand.bet,
                hand.cards[0].rank.is_ace(),
            )
        };

        let first_card = self.draw()?;
        let second_card = self.draw()?;

        let mut first_hand = BlackjackHand::new(vec![first, first_card], bet, true);
        let mut second_hand = BlackjackHand::new(vec![second, second_card], bet, true);

        if is_ace {
            first_hand.status = BlackjackHandStatus::Resolved;
            second_hand.status = BlackjackHandStatus::Resolved;
        }

        self.player_hands[index] = first_hand;
        self.player_hands.insert(index + 1, second_hand);

        if is_ace {
            self.advance()?;
        } else {
            self.active_hand = Some(index);
        }

        Ok(())
    }

    fn open(&mut self) -> AppResult<()> {
        let up_card = self.dealer.cards.first().map(|card| card.rank);
        let peekable = up_card
            .map(|rank| rank.is_ace() || rank.is_ten_value())
            .unwrap_or(false);

        if peekable && self.dealer.is_blackjack() {
            self.finish_without_dealer_draw();
            return Ok(());
        }

        if self.player_hands.len() == 1 && self.player_hands[0].is_blackjack() {
            self.finish_without_dealer_draw();
            return Ok(());
        }

        self.phase = BlackjackPhase::PlayerTurn;
        self.active_hand = Some(0);

        Ok(())
    }

    fn active_index(&self) -> AppResult<usize> {
        if self.phase != BlackjackPhase::PlayerTurn {
            return Err(AppError::ZaNoActiveHand);
        }

        self.active_hand.ok_or(AppError::ZaNoActiveHand)
    }

    fn draw(&mut self) -> AppResult<Card> {
        draw_from(&mut self.deck)
    }

    fn advance(&mut self) -> AppResult<()> {
        if let Some(next) = self
            .player_hands
            .iter()
            .position(|hand| hand.status == BlackjackHandStatus::Active)
        {
            self.active_hand = Some(next);
            return Ok(());
        }

        self.active_hand = None;
        self.finish_after_player_turns()
    }

    fn finish_without_dealer_draw(&mut self) {
        self.phase = BlackjackPhase::Finished;
        self.active_hand = None;
        self.settle_hands();
    }

    fn finish_after_player_turns(&mut self) -> AppResult<()> {
        self.play_dealer()?;
        self.phase = BlackjackPhase::Finished;
        self.active_hand = None;
        self.settle_hands();

        Ok(())
    }

    fn play_dealer(&mut self) -> AppResult<()> {
        while self.dealer.total() < 17 {
            let card = self.draw()?;
            self.dealer.cards.push(card);
        }

        Ok(())
    }

    fn settle_hands(&mut self) {
        let dealer = &self.dealer;
        let mut total = 0u64;

        for hand in &mut self.player_hands {
            if hand.is_blackjack() {
                hand.status = BlackjackHandStatus::Blackjack;
            }

            let (outcome, payout) = settle_hand(hand, dealer);
            hand.outcome = Some(outcome);
            hand.payout = payout;
            total = total.saturating_add(payout);
        }

        self.payout = total;
    }
}

/// The total return of one hand: stake included, integer arithmetic only.
fn settle_hand(hand: &BlackjackHand, dealer: &BlackjackHand) -> (BlackjackOutcome, u64) {
    if hand.is_busted() {
        return (BlackjackOutcome::Lose, 0);
    }

    if hand.is_blackjack() {
        if dealer.is_blackjack() {
            return (BlackjackOutcome::Push, hand.bet);
        }

        return (
            BlackjackOutcome::Blackjack,
            hand.bet.saturating_mul(5) / 2,
        );
    }

    if dealer.is_blackjack() {
        return (BlackjackOutcome::Lose, 0);
    }

    if dealer.is_busted() {
        return (
            BlackjackOutcome::Win,
            hand.bet.saturating_mul(2),
        );
    }

    let player_total = hand.total();
    let dealer_total = dealer.total();

    if player_total > dealer_total {
        (
            BlackjackOutcome::Win,
            hand.bet.saturating_mul(2),
        )
    } else if player_total == dealer_total {
        (BlackjackOutcome::Push, hand.bet)
    } else {
        (BlackjackOutcome::Lose, 0)
    }
}

fn draw_from(deck: &mut Vec<Card>) -> AppResult<Card> {
    deck.pop().ok_or(AppError::ZaDeckExhausted)
}
