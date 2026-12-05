/// Source of dice values and deck positions for `za` (ADR 0013, ADR 0024,
/// ADR 0026).
///
/// The domain decides the die shape and the shuffle algorithm; the adapter
/// decides how the values are drawn.
pub trait RandomSource: Send + Sync {
    /// A single die value in `1..=sides`.
    fn die(&self, sides: u8) -> u8;

    /// A uniform index in `0..upper`. The caller never passes zero.
    fn index(&self, upper: usize) -> usize;
}
