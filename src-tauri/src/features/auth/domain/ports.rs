use std::path::PathBuf;

use crate::core::ids::UserId;
use crate::core::result::AppResult;

use super::password::Password;
use super::password_hash::PasswordHash;
use super::user::User;
use super::username::Username;

/// Persistence port for accounts. Declared here, implemented over SQLite in
/// `infrastructure/` (D9, dependency inversion).
pub trait UserRepository: Send + Sync {
    /// Stores a new account. A username already in use is reported as
    /// `AppError::UsernameTaken` by the storage constraint.
    fn insert(&self, user: &User) -> AppResult<()>;

    fn find_by_username(&self, username: &Username) -> AppResult<Option<User>>;

    /// One account by identity. Used to read the timezone the bank needs
    /// (ADR 0025).
    fn find_by_id(&self, id: &UserId) -> AppResult<Option<User>>;

    /// Every stored account, ordered by username.
    fn list(&self) -> AppResult<Vec<User>>;

    /// Removes one account row.
    fn delete(&self, id: &UserId) -> AppResult<()>;
}

/// Hashing port. The domain decides *that* a password is hashed; the adapter
/// decides how (ADR 0007: Argon2id).
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &Password) -> AppResult<PasswordHash>;

    /// `Ok(false)` means "the password does not match" — a normal outcome,
    /// not an error. `Err` is reserved for a broken stored hash or a failing
    /// implementation.
    fn verify(&self, password: &Password, expected: &PasswordHash) -> AppResult<bool>;
}

/// Port for the per-account game folder (ADR 0007).
///
/// The path is returned to the service only; no command and no DTO ever sees
/// it (§7).
pub trait GameFolderStore: Send + Sync {
    fn create_for(&self, id: &UserId) -> AppResult<PathBuf>;

    fn remove_for(&self, id: &UserId) -> AppResult<()>;
}
