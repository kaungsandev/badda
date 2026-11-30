use serde::{Deserialize, Serialize};

use crate::core::effects::{points_at_level, EffectDefinition};

use crate::features::skills::service::SkillView;

/// One effect as it crosses the IPC boundary, with its value already scaled
/// to the skill's current level (ADR 0021).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillEffectDto {
    pub id: String,
    pub domain: String,
    pub target: String,
    pub operation: String,
    pub value: i32,
    pub chance_percent: u8,
    pub stacking: String,
    pub condition: Option<String>,
}

impl SkillEffectDto {
    fn from_definition(effect: &EffectDefinition, level: u32) -> Self {
        Self {
            id: effect.id.to_owned(),
            domain: effect.domain.as_str().to_owned(),
            target: effect.target.as_str().to_owned(),
            operation: effect.operation.as_str().to_owned(),
            value: points_at_level(effect.value, level),
            chance_percent: effect.chance_percent,
            stacking: effect.stacking.as_str().to_owned(),
            condition: effect.condition.map(str::to_owned),
        }
    }
}

/// One course plus the account's progress in it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillEntryDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub base_cost: u64,
    pub level: u32,
    pub pending_level: Option<u32>,
    pub ready_in_seconds: Option<u64>,
    pub effects: Vec<SkillEffectDto>,
}

impl SkillEntryDto {
    pub fn from_view(view: &SkillView) -> Self {
        let level = view.progress.level();

        Self {
            id: view.skill.id().as_str().to_owned(),
            name: view.skill.name().to_owned(),
            category: view.skill.category().as_str().to_owned(),
            base_cost: view.skill.base_cost(),
            level,
            pending_level: view.progress.pending_level(),
            ready_in_seconds: view.progress.remaining_seconds(view.now_seconds),
            effects: view
                .skill
                .effects()
                .iter()
                .map(|effect| SkillEffectDto::from_definition(effect, level))
                .collect(),
        }
    }
}

/// Request of `skills.list_skills`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSkillsRequestDto {
    pub user_id: String,
}

/// Response of `skills.list_skills`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillListDto {
    pub skills: Vec<SkillEntryDto>,
}

/// Request of `skills.learn_skill`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnSkillRequestDto {
    pub user_id: String,
    pub skill_id: String,
}

/// Response of `skills.learn_skill`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnedSkillDto {
    pub skill: SkillEntryDto,
}
