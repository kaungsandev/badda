use crate::core::ids::UserId;

use super::password_hash::PasswordHash;
use super::timezone::Timezone;
use super::username::Username;

/// A stored player account: identity, display name, password hash and the
/// account's IANA timezone (ADR 0007, ADR 0025).
///
/// The plain password never appears in this type and is never stored — only
/// the Argon2id PHC string produced by `PasswordHasher` (ADR 0007).
#[derive(Debug, Clone)]
pub struct User {
    id: UserId,
    username: Username,
    password_hash: PasswordHash,
    timezone: Timezone,
}

impl User {
    pub fn new(
        id: UserId,
        username: Username,
        password_hash: PasswordHash,
        timezone: Timezone,
    ) -> Self {
        Self {
            id,
            username,
            password_hash,
            timezone,
        }
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn username(&self) -> &Username {
        &self.username
    }

    pub fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub fn timezone(&self) -> &Timezone {
        &self.timezone
    }
}
