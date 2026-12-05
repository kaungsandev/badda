use std::sync::Arc;

use crate::core::error::AppError;
use crate::core::ids::UserId;
use crate::core::result::AppResult;

use crate::features::auth::domain::{
    GameFolderStore, Password, PasswordHasher, Timezone, User, UserRepository, Username,
};

/// Use cases of the `auth` feature: one method per command (ADR 0007).
///
/// Everything here is storage-agnostic. The SQLite repository, the Argon2id
/// hasher and the filesystem adapter are injected as trait objects.
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    passwords: Arc<dyn PasswordHasher>,
    folders: Arc<dyn GameFolderStore>,
}

impl AuthService {
    pub fn new(
        users: Arc<dyn UserRepository>,
        passwords: Arc<dyn PasswordHasher>,
        folders: Arc<dyn GameFolderStore>,
    ) -> Self {
        Self {
            users,
            passwords,
            folders,
        }
    }

    /// Creates an account and its game folder.
    ///
    /// The row is written first so the `UNIQUE` constraint decides username
    /// conflicts. If the folder cannot be created, the row and any partial
    /// folder are removed and the folder error is returned — a player never
    /// exists without the folder that holds their data.
    pub fn register(
        &self,
        raw_username: &str,
        raw_password: &str,
        raw_timezone: &str,
    ) -> AppResult<User> {
        let username = Username::parse(raw_username)?;
        let password = Password::parse(raw_password)?;
        let timezone = Timezone::parse(raw_timezone)?;
        let password_hash = self.passwords.hash(&password)?;

        let user = User::new(UserId::generate(), username, password_hash, timezone);

        self.users.insert(&user)?;

        if let Err(error) = self.folders.create_for(user.id()) {
            tracing::error!(
                %error,
                "game folder could not be created; rolling the new account back"
            );

            if let Err(cleanup) = self.folders.remove_for(user.id()) {
                tracing::warn!(%cleanup, "partial game folder could not be removed");
            }

            if let Err(cleanup) = self.users.delete(user.id()) {
                tracing::warn!(%cleanup, "account row could not be removed");
            }

            return Err(error);
        }

        Ok(user)
    }

    /// Verifies an existing account.
    ///
    /// A missing account and a wrong password return the same error so the
    /// response does not reveal which usernames exist.
    pub fn sign_in(&self, raw_username: &str, raw_password: &str) -> AppResult<User> {
        let username = Username::parse(raw_username)?;
        let password = Password::parse(raw_password)?;

        let user = self
            .users
            .find_by_username(&username)?
            .ok_or(AppError::InvalidCredentials)?;

        if !self.passwords.verify(&password, user.password_hash())? {
            return Err(AppError::InvalidCredentials);
        }

        Ok(user)
    }

    /// Every stored account, ordered by username.
    ///
    /// Read-only and subject to no rule of its own: the repository decides the
    /// order, the caller decides what to do with the list.
    pub fn list_users(&self) -> AppResult<Vec<User>> {
        self.users.list()
    }

    /// The IANA timezone of one account (ADR 0025).
    ///
    /// The bank calls this through `AuthPort`; a missing row means the account
    /// the request named no longer exists.
    pub fn timezone(&self, raw_user_id: &str) -> AppResult<String> {
        let user_id = UserId::parse(raw_user_id)?;

        let user = self
            .users
            .find_by_id(&user_id)?
            .ok_or(AppError::AccountNotFound)?;

        Ok(user.timezone().as_str().to_owned())
    }

    /// Attempts to remove both resources even if one removal fails.
    ///
    /// The account row and game folder have no shared transaction and deletion
    /// has no compensation path.
    pub fn delete_user(&self, raw_user_id: &str) -> AppResult<UserId> {
        let user_id = UserId::parse(raw_user_id).map_err(|error| {
            tracing::error!(%error, "account deletion received an invalid account identifier");
            AppError::UserDeletionFailed
        })?;

        let account_result = self.users.delete(&user_id);
        let folder_result = self.folders.remove_for(&user_id);

        if let Err(error) = &account_result {
            tracing::error!(%error, "account row could not be deleted");
        }

        if let Err(error) = &folder_result {
            tracing::error!(%error, "account folder could not be deleted");
        }

        if account_result.is_err() || folder_result.is_err() {
            return Err(AppError::UserDeletionFailed);
        }

        Ok(user_id)
    }
}
