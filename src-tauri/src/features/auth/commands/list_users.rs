use std::sync::Arc;

use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;
use crate::core::traits::AuthPort;

use crate::features::auth::dto::UserDto;

/// `auth.list_users` — every stored account, ordered by username.
///
/// Thin adapter: one service call, mapped to the DTO. The start page uses it to
/// offer existing accounts; only identity, display name and timezone cross the
/// boundary, never a hash or a folder path.
#[tauri::command(rename = "auth.list_users")]
pub async fn list_users(auth: State<'_, Arc<dyn AuthPort>>) -> CommandOutcome<Vec<UserDto>> {
    let result: AppResult<Vec<UserDto>> = auth
        .list_users()
        .map(|users| users.into_iter().map(UserDto::from).collect());

    Ok(CommandResponse::from_result(result))
}
