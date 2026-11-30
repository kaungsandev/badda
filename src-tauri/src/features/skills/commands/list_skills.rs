use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::skills::dto::{ListSkillsRequestDto, SkillEntryDto, SkillListDto};
use crate::features::skills::SkillsHandle;

/// `skills.list_skills` — the catalogue with one account's progress.
///
/// A pending level whose real-world wait has elapsed is completed by this read.
#[tauri::command(rename = "skills.list_skills")]
pub async fn list_skills(
    skills: State<'_, SkillsHandle>,
    request: ListSkillsRequestDto,
) -> CommandOutcome<SkillListDto> {
    let result: AppResult<SkillListDto> = skills.list(&request.user_id).map(|views| SkillListDto {
        skills: views.iter().map(SkillEntryDto::from_view).collect(),
    });

    Ok(CommandResponse::from_result(result))
}
