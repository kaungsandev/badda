/// Identity of one course in the skills catalogue.
///
/// Course ids are authored in the catalogue, not generated: they are stable
/// keys in `skill_progress` and in the IPC contract.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SkillId(String);

impl SkillId {
    pub fn new(raw: &str) -> Self {
        Self(raw.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
