//! Pure rules of the skills feature: catalogue entries, level cost and the
//! real-world wait for timed levels (ADR 0023).
//!
//! The domain never reads a clock. The service passes elapsed wall-clock
//! seconds in; here they are only numbers.

use crate::core::effects::EffectDefinition;
use crate::core::error::AppError;
use crate::core::result::AppResult;

use super::SkillId;

/// Grouping of a course, used for display only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillCategory {
    Technical,
    Operations,
    People,
}

impl SkillCategory {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Technical => "technical",
            Self::Operations => "operations",
            Self::People => "people",
        }
    }
}

/// One course in the static catalogue.
#[derive(Debug, Clone)]
pub struct Skill {
    id: SkillId,
    name: &'static str,
    category: SkillCategory,
    base_cost: u64,
    effects: Vec<EffectDefinition>,
}

impl Skill {
    pub fn new(
        id: SkillId,
        name: &'static str,
        category: SkillCategory,
        base_cost: u64,
        effects: Vec<EffectDefinition>,
    ) -> Self {
        Self {
            id,
            name,
            category,
            base_cost,
            effects,
        }
    }

    pub fn id(&self) -> &SkillId {
        &self.id
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn category(&self) -> SkillCategory {
        self.category
    }

    pub fn base_cost(&self) -> u64 {
        self.base_cost
    }

    pub fn effects(&self) -> &[EffectDefinition] {
        &self.effects
    }
}

/// One account's progress in one skill.
///
/// `level` is the level already owned. `pending_level` is the level being
/// learned when a real-world wait applies; `pending_started_at` is a plain
/// Unix-seconds value supplied by the service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillProgress {
    skill_id: SkillId,
    level: u32,
    pending_level: Option<u32>,
    pending_started_at: Option<u64>,
}

impl SkillProgress {
    pub fn empty(skill_id: SkillId) -> Self {
        Self {
            skill_id,
            level: 0,
            pending_level: None,
            pending_started_at: None,
        }
    }

    pub fn new(
        skill_id: SkillId,
        level: u32,
        pending_level: Option<u32>,
        pending_started_at: Option<u64>,
    ) -> Self {
        Self {
            skill_id,
            level,
            pending_level,
            pending_started_at,
        }
    }

    pub fn skill_id(&self) -> &SkillId {
        &self.skill_id
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn pending_level(&self) -> Option<u32> {
        self.pending_level
    }

    pub fn pending_started_at(&self) -> Option<u64> {
        self.pending_started_at
    }

    pub fn begin(&mut self, target: u32, now_seconds: u64) {
        self.pending_level = Some(target);
        self.pending_started_at = Some(now_seconds);
    }

    /// Completes a ready pending level. Called only after `is_ready`.
    pub fn complete(&mut self) {
        if let Some(target) = self.pending_level.take() {
            self.level = target;
        }

        self.pending_started_at = None;
    }

    /// Seconds left on the pending level, or `None` when nothing is pending.
    pub fn remaining_seconds(&self, now_seconds: u64) -> Option<u64> {
        let target = self.pending_level?;
        let started = self.pending_started_at?;

        Some(wait_seconds(target).saturating_sub(now_seconds.saturating_sub(started)))
    }
}

/// Price of reaching `level`: the course's authored base cost times the level.
pub fn level_cost(base_cost: u64, level: u32) -> AppResult<u64> {
    base_cost
        .checked_mul(u64::from(level))
        .ok_or(AppError::SkillCostOverflow)
}

/// Real-world seconds needed to reach `level`.
///
/// Levels through 100 need no wait. From 101 onward each level adds ten
/// minutes: 101 → 600 s, 102 → 1,200 s, 103 → 1,800 s.
pub const fn wait_seconds(level: u32) -> u64 {
    if level <= 100 {
        return 0;
    }

    ((level as u64) - 100) * 600
}

/// Whether a pending level has waited long enough.
pub const fn is_ready(started_at_seconds: u64, now_seconds: u64, target: u32) -> bool {
    now_seconds.saturating_sub(started_at_seconds) >= wait_seconds(target)
}
