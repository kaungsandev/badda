use crate::core::result::AppResult;

/// Cross-feature port for local account operations (ADR 0007, ADR 0010).
///
/// `app::state` mounts an implementation as `Arc<dyn AuthPort>`; commands
/// depend on this trait, never on the `auth` feature module. A second feature
/// that needs the signed-in player reads it through here, not through an
/// import of `features::auth`.
pub trait AuthPort: Send + Sync {
    /// Create a new account and its game folder.
    fn register(&self, username: &str, password: &str) -> AppResult<AuthenticatedUser>;

    /// Verify an existing account's credentials.
    fn sign_in(&self, username: &str, password: &str) -> AppResult<AuthenticatedUser>;

    /// Every stored account, ordered by username. Carries no credential
    /// material: identity and display name only.
    fn list_users(&self) -> AppResult<Vec<AuthenticatedUser>>;

    /// Permanently removes an account and its game folder; returns its UUID.
    fn delete_user(&self, user_id: &str) -> AppResult<String>;
}

/// What a successful credential operation yields: the account identity and
/// its display name. Deliberately no filesystem path (§7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedUser {
    pub id: String,
    pub username: String,
}
