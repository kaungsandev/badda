//! Domain of the `skills` feature (ADR 0023).
//!
//! Pure rules and the persistence trait: no `rusqlite`, no `tauri`, no
//! filesystem, no clock.

mod catalogue;
mod ports;
mod skill;
mod skill_id;

pub use catalogue::all as catalogue;
pub use ports::SkillRepository;
pub use skill::{
    is_ready, level_cost, wait_seconds, Skill, SkillCategory, SkillProgress,
};
pub use skill_id::SkillId;
