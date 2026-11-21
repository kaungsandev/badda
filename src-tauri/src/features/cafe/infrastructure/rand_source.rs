use rand::RngExt;

use crate::features::cafe::domain::RandomSource;

/// `RandomSource` over the `rand` crate's thread-local generator (ADR 0013).
///
/// Carries no state: every call borrows the thread-local generator for its own
/// duration, so the adapter is `Send + Sync` without holding a generator.
pub struct ThreadRandomSource;

impl ThreadRandomSource {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ThreadRandomSource {
    fn default() -> Self {
        Self::new()
    }
}

impl RandomSource for ThreadRandomSource {
    fn index(&self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }

        rand::rng().random_range(0..upper)
    }

    fn seconds(&self, min: u32, max: u32) -> u32 {
        if max <= min {
            return min;
        }

        rand::rng().random_range(min..=max)
    }
}
