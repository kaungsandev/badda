/// Source of the two random choices the cafe rules need (ADR 0013).
///
/// Declared in the domain: the rules decide *how many* options to choose from,
/// the adapter decides *which* generator produces the answer.
pub trait RandomSource: Send + Sync {
    /// Uniform index in `0..upper`. The caller never passes zero.
    fn index(&self, upper: usize) -> usize;

    /// Uniform whole number of seconds in `min..=max`.
    fn seconds(&self, min: u32, max: u32) -> u32;
}
