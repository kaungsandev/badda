use crate::core::ids::OwnedItemId;
use crate::core::result::AppResult;

/// Cross-feature port for local account operations (ADR 0007, ADR 0010).
///
/// `app::state` mounts an implementation as `Arc<dyn AuthPort>`; commands
/// depend on this trait, never on the `auth` feature module. A second feature
/// that needs the signed-in player reads it through here, not through an
/// import of `features::auth`.
pub trait AuthPort: Send + Sync {
    /// Create a new account and its game folder.
    fn register(
        &self,
        username: &str,
        password: &str,
        timezone: &str,
    ) -> AppResult<AuthenticatedUser>;

    /// Verify an existing account's credentials.
    fn sign_in(&self, username: &str, password: &str) -> AppResult<AuthenticatedUser>;

    /// The IANA timezone stored on one account. Used by the bank to decide the
    /// local day; the caller never supplies the timezone itself.
    fn timezone(&self, user_id: &str) -> AppResult<String>;

    /// Every stored account, ordered by username. Carries no credential
    /// material: identity, display name and timezone only.
    fn list_users(&self) -> AppResult<Vec<AuthenticatedUser>>;

    /// Permanently removes an account and its game folder; returns its UUID.
    fn delete_user(&self, user_id: &str) -> AppResult<String>;
}

/// What a successful credential operation yields: the account identity, its
/// display name and its IANA timezone. Deliberately no filesystem path (§7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedUser {
    pub id: String,
    pub username: String,
    pub timezone: String,
}

/// One ordered step of building a cafe cup (ADR 0014).
///
/// Declared in the kernel because `CafePort` carries it; the cafe feature maps
/// it to its own domain component enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CafeComponent {
    Size,
    Base,
    Temperature,
    Milk,
    Flavour,
    Extra,
    Sugar,
    Serve,
}

/// Cross-feature port for the cafe part-time job (ADR 0013, ADR 0014).
///
/// The menu and shift payloads stay in the feature: the associated types keep
/// their shapes out of the kernel while commands depend only on this trait.
pub trait CafePort: Send + Sync {
    type Menu;
    type Shift;

    /// The static component catalogue.
    fn menu(&self) -> Self::Menu;

    /// Opens a shift owned by `user_id`; the payout is credited to that wallet
    /// when the shift closes (ADR 0015).
    fn start_shift(&self, user_id: &str) -> AppResult<Self::Shift>;

    /// The current or last finished shift, or `None` when none was started.
    fn get_shift(&self) -> AppResult<Option<Self::Shift>>;

    fn accept_order(&self, order_id: u32) -> AppResult<Self::Shift>;

    /// `option_id` is ignored for the closing `serve` step.
    fn add_component(&self, component: CafeComponent, option_id: &str) -> AppResult<Self::Shift>;

    fn abandon_shift(&self) -> AppResult<Self::Shift>;
}

/// Cross-feature port for the player's wallet (ADR 0015, ADR 0016).
///
/// One balance per account, in whole game units. The wallet feature implements
/// this; any feature that needs money reads and writes through here, never
/// through an import of `features::wallet`.
pub trait WalletPort: Send + Sync {
    /// Current balance. An account without a row answers `0`.
    fn balance(&self, user_id: &str) -> AppResult<u64>;

    /// Adds `amount` to the account and returns the new balance.
    ///
    /// Callers: the cafe at shift close (ADR 0015), za dice returns (ADR 0024),
    /// za blackjack settlement and refunds (ADR 0026), the bank on a withdrawal
    /// (ADR 0025), and the market when a granted item could not be stored
    /// (ADR 0016). No command exposes it.
    fn credit(&self, user_id: &str, amount: u64) -> AppResult<u64>;

    /// Removes `amount` from the account and returns the new balance.
    ///
    /// One conditional statement decides affordability; a short balance answers
    /// `wallet.insufficient_funds`. Called by the market purchase service, the
    /// skills learning service, the za dice service, the za blackjack deal,
    /// double and split paths, and the bank deposit and fixed-opening paths
    /// (ADR 0016, ADR 0022, ADR 0024, ADR 0025, ADR 0026). No command exposes
    /// it.
    fn spend(&self, user_id: &str, amount: u64) -> AppResult<u64>;
}

/// Cross-feature port for the items a player owns (ADR 0018).
///
/// The inventory feature implements this; the market grants a purchased item
/// through here, never through an import of `features::inventory`.
pub trait InventoryPort: Send + Sync {
    /// Stores one owned copy of `product_id` with its full lifespan.
    fn grant(
        &self,
        user_id: &str,
        product_id: &str,
        lifespan_cups: u64,
    ) -> AppResult<OwnedItemId>;
}
