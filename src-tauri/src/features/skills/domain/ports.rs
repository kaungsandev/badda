use crate::core::result::AppResult;

use super::SkillProgress;

/// Persistence boundary of the skills feature (repository pattern).
///
/// Implemented by `infrastructure/sqlite_skill_repository.rs`; the service
/// depends on this trait, never on SQLite.
pub trait SkillRepository: Send + Sync {
    /// One account's progress in one course. A course never learned answers an
    /// empty progress at level `0`.
    fn progress(&self, user_id: &str, skill_id: &str) -> AppResult<SkillProgress>;

    /// Every row of one account, including level `0` rows that have a pending
    /// learning.
    fn list_progress(&self, user_id: &str) -> AppResult<Vec<SkillProgress>>;

    /// Inserts or replaces one row, keyed by `(user_id, skill_id)`.
    fn save_progress(&self, user_id: &str, progress: &SkillProgress) -> AppResult<()>;
}
