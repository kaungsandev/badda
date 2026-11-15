use serde::{Deserialize, Serialize};

use crate::core::traits::AuthenticatedUser;

/// Response of `auth.register_user` and `auth.sign_in` (ADR 0003).
///
/// Identity and display name only: the game folder path never crosses the IPC
/// boundary (§7). Mirrored in `src/features/auth/api/types.ts`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: String,
    pub username: String,
}

impl From<AuthenticatedUser> for UserDto {
    fn from(user: AuthenticatedUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
        }
    }
}
