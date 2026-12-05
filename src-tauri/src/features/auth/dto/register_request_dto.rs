use serde::{Deserialize, Serialize};

/// Request of `auth.register_user` (ADR 0003, ADR 0025).
///
/// Mirrored field-for-field in `src/features/auth/api/types.ts`. The timezone
/// is an IANA zone name chosen at account creation; the core validates it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequestDto {
    pub username: String,
    pub password: String,
    pub timezone: String,
}
