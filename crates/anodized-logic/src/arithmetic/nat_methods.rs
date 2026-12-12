use super::{NatOperand, nat};

impl nat {
    /// Raises this natural number to a natural power. The zeroth power is one.
    pub fn pow(&self, exp: impl NatOperand) -> Self {
        Self(num_traits::Pow::pow(&self.0, &exp.as_nat().0))
    }

    /// Counts the one bits in the binary expansion.
    pub fn count_ones(&self) -> Self {
        Self::from(self.0.count_ones())
    }

    /// Counts zero bits up to the highest set bit, excluding leading zeros.
    /// For example, `0b100` has two zero bits. Zero has no significant bits.
    pub fn count_zeros(&self) -> Self {
        Self::from(self.0.bits() - self.0.count_ones())
    }

    /// Counts consecutive one bits starting at the least significant bit.
    pub fn trailing_ones(&self) -> Self {
        Self::from(self.0.trailing_ones())
    }

    /// Counts zeros before the lowest set bit. Returns `None` for zero.
    pub fn trailing_zeros(&self) -> Option<Self> {
        self.0.trailing_zeros().map(Self::from)
    }
}
