use std::sync::Arc;

use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;
use crate::core::traits::AuthPort;

use crate::features::auth::dto::{DeleteUserRequestDto, DeletedUserDto};

/// `auth.delete_user` — permanently remove an account and its game folder.
#[tauri::command(rename = "auth.delete_user")]
pub async fn delete_user(
    auth: State<'_, Arc<dyn AuthPort>>,
    request: DeleteUserRequestDto,
) -> CommandOutcome<DeletedUserDto> {
    let result: AppResult<DeletedUserDto> = auth
        .delete_user(&request.user_id)
        .map(DeletedUserDto::from);

    Ok(CommandResponse::from_result(result))
}
