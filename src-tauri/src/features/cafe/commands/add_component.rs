use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::cafe::dto::{AddComponentRequestDto, ShiftDto};
use crate::features::cafe::CafeHandle;

/// `cafe.add_component` — place one component, or serve on the closing step.
///
/// The step must be the next one of the ticket and the option must match it;
/// anything else answers `cafe.wrong_component` and does not advance.
#[tauri::command(rename = "cafe.add_component")]
pub async fn add_component(
    cafe: State<'_, CafeHandle>,
    request: AddComponentRequestDto,
) -> CommandOutcome<ShiftDto> {
    let result: AppResult<ShiftDto> =
        cafe.add_component(request.component.into(), &request.option_id);

    Ok(CommandResponse::from_result(result))
}
