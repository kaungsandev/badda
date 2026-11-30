use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::error::AppError;
use crate::core::result::AppResult;
use crate::core::traits::WalletPort;

use crate::features::skills::domain::{
    catalogue, is_ready, level_cost, wait_seconds, Skill, SkillProgress, SkillRepository,
};

/// One catalogue entry paired with one account's progress.
pub struct SkillView {
    pub skill: Skill,
    pub progress: SkillProgress,
    /// Wall-clock seconds of this read, used to express the remaining wait.
    pub now_seconds: u64,
}

/// Use cases of the skills feature: list the catalogue and learn the next level
/// of one course. The wallet is the only source of money (ADR 0015, ADR 0022).
pub struct SkillService {
    repository: Arc<dyn SkillRepository>,
    wallet: Arc<dyn WalletPort>,
}

impl SkillService {
    pub fn new(repository: Arc<dyn SkillRepository>, wallet: Arc<dyn WalletPort>) -> Self {
        Self {
            repository,
            wallet,
        }
    }

    /// Every course with the account's current level. A pending level whose
    /// real-world wait has elapsed is completed on read.
    pub fn list(&self, user_id: &str) -> AppResult<Vec<SkillView>> {
        let now = now_seconds()?;
        let mut stored = self.repository.list_progress(user_id)?;

        for progress in &mut stored {
            if let Some(target) = progress.pending_level() {
                let started = progress
                    .pending_started_at()
                    .ok_or(AppError::SkillClockUnavailable)?;

                if is_ready(started, now, target) {
                    progress.complete();
                    self.repository.save_progress(user_id, progress)?;
                }
            }
        }

        Ok(catalogue()
            .into_iter()
            .map(|skill| {
                let progress = stored
                    .iter()
                    .find(|progress| progress.skill_id() == skill.id())
                    .cloned()
                    .unwrap_or_else(|| SkillProgress::empty(skill.id().clone()));

                SkillView {
                    skill,
                    progress,
                    now_seconds: now,
                }
            })
            .collect())
    }

    /// Pays for and starts the next level of one course.
    ///
    /// Levels through 100 take effect immediately. From level 101 the paid
    /// level is pending until its real-world wait has elapsed; a call during
    /// the wait is rejected with `skills.learning_in_progress`.
    pub fn learn(&self, user_id: &str, skill_id: &str) -> AppResult<SkillView> {
        let now = now_seconds()?;

        let skill = catalogue()
            .into_iter()
            .find(|skill| skill.id().as_str() == skill_id)
            .ok_or(AppError::SkillUnknown)?;

        let mut progress = self.repository.progress(user_id, skill_id)?;

        if let Some(target) = progress.pending_level() {
            let started = progress
                .pending_started_at()
                .ok_or(AppError::SkillClockUnavailable)?;

            if !is_ready(started, now, target) {
                return Err(AppError::SkillLearningInProgress);
            }

            progress.complete();
            self.repository.save_progress(user_id, &progress)?;
        }

        let target = progress
            .level()
            .checked_add(1)
            .ok_or(AppError::SkillLevelOverflow)?;
        let cost = level_cost(skill.base_cost(), target)?;

        self.wallet.spend(user_id, cost)?;

        progress.begin(target, now);

        if wait_seconds(target) == 0 {
            progress.complete();
        }

        if let Err(error) = self.repository.save_progress(user_id, &progress) {
            // The debit committed before the write. Give the money back rather
            // than leave an unpaid or half-paid level behind (ADR 0022).
            if let Err(refund_error) = self.wallet.credit(user_id, cost) {
                tracing::error!(%refund_error, "skill learning refund could not be credited");
            }

            return Err(error);
        }

        Ok(SkillView {
            skill,
            progress,
            now_seconds: now,
        })
    }
}

fn now_seconds() -> AppResult<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|error| {
            tracing::error!(%error, "system clock is before the Unix epoch");
            AppError::SkillClockUnavailable
        })
}
