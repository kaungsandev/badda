use std::sync::Arc;

use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;
use crate::core::traits::AuthPort;

use crate::features::auth::dto::{RegisterRequestDto, UserDto};

/// `auth.register_user` — create an account, hashed password, timezone and
/// game folder.
///
/// Thin adapter: deserialise, call one service method, map to the DTO. Every
/// rule lives in `service::AuthService::register`.
///
/// Async so the command runs on Tauri's runtime instead of the UI thread:
/// Argon2id is deliberately slow and SQLite does real file IO. The envelope is
/// returned inside `Ok` because Tauri requires an async command with a
/// borrowed argument to answer a `Result`; failures stay in the envelope.
#[tauri::command(rename = "auth.register_user")]
pub async fn register_user(
    auth: State<'_, Arc<dyn AuthPort>>,
    request: RegisterRequestDto,
) -> CommandOutcome<UserDto> {
    let result: AppResult<UserDto> = auth
        .register(&request.username, &request.password, &request.timezone)
        .map(UserDto::from);

    Ok(CommandResponse::from_result(result))
}
