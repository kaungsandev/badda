use serde::{Deserialize, Serialize};

/// Request of `auth.sign_in` (ADR 0003).
///
/// Mirrored field-for-field in `src/features/auth/api/types.ts`. The plain
/// password exists only in this struct and in `domain::Password`; it is never
/// written to storage or to a log. Registration uses `RegisterRequestDto`
/// because it also carries the account timezone (ADR 0025).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsDto {
    pub username: String,
    pub password: String,
}
