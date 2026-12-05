use rand::RngExt;

use crate::features::za::domain::RandomSource;

/// `RandomSource` over `rand`'s thread-local generator (ADR 0013, ADR 0026).
pub struct ThreadRandomSource;

impl ThreadRandomSource {
    pub fn new() -> Self {
        Self
    }
}

impl RandomSource for ThreadRandomSource {
    fn die(&self, sides: u8) -> u8 {
        if sides == 0 {
            return 0;
        }
        rand::rng().random_range(1..=sides)
    }

    fn index(&self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        rand::rng().random_range(0..upper)
    }
}
