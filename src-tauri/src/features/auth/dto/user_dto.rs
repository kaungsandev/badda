use serde::{Deserialize, Serialize};

use crate::core::traits::AuthenticatedUser;

/// Response of `auth.register_user`, `auth.sign_in` and `auth.list_users`
/// (ADR 0003, ADR 0025).
///
/// Identity, display name and the account's IANA timezone only: the game folder
/// path never crosses the IPC boundary (§7). Mirrored in
/// `src/features/auth/api/types.ts`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: String,
    pub username: String,
    pub timezone: String,
}

impl From<AuthenticatedUser> for UserDto {
    fn from(user: AuthenticatedUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
            timezone: user.timezone,
        }
    }
}
