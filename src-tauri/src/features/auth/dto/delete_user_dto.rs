use serde::{Deserialize, Serialize};

/// Request of `auth.delete_user` (ADR 0010).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteUserRequestDto {
    pub user_id: String,
}

/// Response of `auth.delete_user` (ADR 0010).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedUserDto {
    pub user_id: String,
}

impl From<String> for DeletedUserDto {
    fn from(user_id: String) -> Self {
        Self { user_id }
    }
}
