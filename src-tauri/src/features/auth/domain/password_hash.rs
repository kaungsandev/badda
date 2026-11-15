/// An Argon2id PHC string, as produced by the `argon2` crate (ADR 0007).
///
/// Opaque on purpose: the domain never parses, compares or re-derives it. The
/// hashing adapter owns every detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
