use crate::core::ids::UserId;

use super::password_hash::PasswordHash;
use super::username::Username;

/// A stored player account: identity, display name and password hash.
///
/// The plain password never appears in this type and is never stored — only
/// the Argon2id PHC string produced by `PasswordHasher` (ADR 0007).
#[derive(Debug, Clone)]
pub struct User {
    id: UserId,
    username: Username,
    password_hash: PasswordHash,
}

impl User {
    pub fn new(id: UserId, username: Username, password_hash: PasswordHash) -> Self {
        Self {
            id,
            username,
            password_hash,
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
}
