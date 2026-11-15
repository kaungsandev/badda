use std::sync::Arc;

use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;
use crate::core::traits::AuthPort;

use crate::features::auth::dto::{CredentialsDto, UserDto};

/// `auth.sign_in` — verify an existing account's credentials.
///
/// Thin adapter: deserialise, call one service method, map to the DTO. A
/// missing account and a wrong password both yield
/// `auth.invalid_credentials`.
///
/// Async so verification runs off the UI thread, like registration; the
/// envelope is returned inside `Ok` for the same Tauri requirement.
#[tauri::command(rename = "auth.sign_in")]
pub async fn sign_in(
    auth: State<'_, Arc<dyn AuthPort>>,
    request: CredentialsDto,
) -> CommandOutcome<UserDto> {
    let result: AppResult<UserDto> = auth
        .sign_in(&request.username, &request.password)
        .map(UserDto::from);

    Ok(CommandResponse::from_result(result))
}
