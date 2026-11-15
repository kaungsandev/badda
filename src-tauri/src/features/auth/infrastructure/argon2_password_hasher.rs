use argon2::password_hash::{
    phc::PasswordHash as PhcPasswordHash, PasswordHasher as _, PasswordVerifier as _,
};
use argon2::Argon2;

use crate::core::error::AppError;
use crate::core::result::AppResult;

use crate::features::auth::domain::{Password, PasswordHash, PasswordHasher};

/// Argon2id password hashing (ADR 0007).
///
/// `Argon2::default()` is the Argon2id v19 profile with the crate's
/// recommended parameters; `hash_password` generates a random salt per
/// password, and the PHC string carries algorithm, parameters and salt, so a
/// future parameter change stays verifiable.
pub struct Argon2PasswordHasher;

impl Argon2PasswordHasher {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Argon2PasswordHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordHasher for Argon2PasswordHasher {
    fn hash(&self, password: &Password) -> AppResult<PasswordHash> {
        let hashed = Argon2::default()
            .hash_password(password.secret().as_bytes())
            .map_err(|error| {
                tracing::error!(%error, "password could not be hashed");
                AppError::PasswordHashingFailed
            })?;

        Ok(PasswordHash::new(hashed.to_string()))
    }

    fn verify(&self, password: &Password, expected: &PasswordHash) -> AppResult<bool> {
        let stored = PhcPasswordHash::new(expected.as_str()).map_err(|error| {
            tracing::error!(%error, "stored password hash is not a valid PHC string");
            AppError::PasswordHashingFailed
        })?;

        match Argon2::default().verify_password(password.secret().as_bytes(), &stored) {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::PasswordInvalid) => Ok(false),
            Err(error) => {
                tracing::error!(%error, "password could not be verified");
                Err(AppError::PasswordHashingFailed)
            }
        }
    }
}
