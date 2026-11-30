use tauri::State;

use crate::core::error::{CommandOutcome, CommandResponse};
use crate::core::result::AppResult;

use crate::features::skills::dto::{LearnedSkillDto, LearnSkillRequestDto, SkillEntryDto};
use crate::features::skills::SkillsHandle;

/// `skills.learn_skill` — pays for and starts the next level of one course.
#[tauri::command(rename = "skills.learn_skill")]
pub async fn learn_skill(
    skills: State<'_, SkillsHandle>,
    request: LearnSkillRequestDto,
) -> CommandOutcome<LearnedSkillDto> {
    let result: AppResult<LearnedSkillDto> =
        skills.learn(&request.user_id, &request.skill_id).map(|view| LearnedSkillDto {
            skill: SkillEntryDto::from_view(&view),
        });

    Ok(CommandResponse::from_result(result))
}
