use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::MenuDto;
use crate::features::cafe::CafeHandle;

/// `cafe.get_menu` — the component catalogue.
///
/// Read-only and infallible: the catalogue is a static part of the rules.
#[tauri::command(rename = "cafe.get_menu")]
pub async fn get_menu(cafe: State<'_, CafeHandle>) -> CommandOutcome<MenuDto> {
    let result: AppResult<MenuDto> = Ok(cafe.menu());

    Ok(CommandResponse::from_result(result))
}
