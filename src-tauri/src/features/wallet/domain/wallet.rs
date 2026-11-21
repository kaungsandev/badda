/// The player's money, in whole game units.
///
/// The balance is unsigned, so it is never negative by construction. It grows
/// through a credit (ADR 0015) and shrinks through a spend (ADR 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wallet {
    balance: u64,
}

impl Wallet {
    /// A wallet that has never been credited.
    pub fn empty() -> Self {
        Self { balance: 0 }
    }

    pub fn new(balance: u64) -> Self {
        Self { balance }
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }
}
