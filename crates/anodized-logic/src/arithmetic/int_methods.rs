use super::{NatOperand, int, nat};
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{CheckedEuclid, Euclid, One, Signed, Zero};

impl int {
    /// Raises this integer to a nonnegative power. The zeroth power is one.
    /// Use an unsigned literal such as `3u8`, a [`nat`](super::nat), or a reference to either.
    /// Convert signed inputs explicitly with [`nat::try_from`](super::nat).
    ///
    /// ```compile_fail
    /// use anodized_logic::arithmetic::int;
    /// let _ = int::from(2).pow(-1i32);
    /// ```
    pub fn pow(&self, exp: impl NatOperand) -> Self {
        Self(num_traits::Pow::pow(&self.0, &exp.as_nat().0))
    }
    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }
    pub fn unsigned_abs(&self) -> Self {
        self.abs()
    }
    pub fn abs_diff(&self, rhs: impl Into<Self>) -> Self {
        (self - rhs.into()).abs()
    }
    pub fn signum(&self) -> Self {
        Self(self.0.signum())
    }
    pub fn is_positive(&self) -> bool {
        self.0.is_positive()
    }
    pub fn is_negative(&self) -> bool {
        self.0.is_negative()
    }
    /// Arithmetic mean rounded toward zero.
    pub fn midpoint(&self, rhs: impl Into<Self>) -> Self {
        (self + rhs.into()) / 2
    }

    /// Floor of the square root. Panics for negative integers.
    pub fn isqrt(&self) -> Self {
        Self(self.0.sqrt())
    }
    pub fn checked_isqrt(&self) -> Option<Self> {
        (!self.is_negative()).then(|| self.isqrt())
    }

    /// Truncating division. Returns `None` for a zero divisor.
    pub fn checked_div(&self, rhs: impl Into<Self>) -> Option<Self> {
        self.0.checked_div(&rhs.into().0).map(Self)
    }

    /// Truncating remainder. Returns `None` for a zero divisor.
    pub fn checked_rem(&self, rhs: impl Into<Self>) -> Option<Self> {
        let rhs = rhs.into();
        (!rhs.0.is_zero()).then(|| self % rhs)
    }

    /// Euclidean quotient. Returns `None` for a zero divisor.
    pub fn checked_div_euclid(&self, rhs: impl Into<Self>) -> Option<Self> {
        self.0.checked_div_euclid(&rhs.into().0).map(Self)
    }

    /// Euclidean remainder. Returns `None` for a zero divisor.
    pub fn checked_rem_euclid(&self, rhs: impl Into<Self>) -> Option<Self> {
        self.0.checked_rem_euclid(&rhs.into().0).map(Self)
    }

    /// Euclidean quotient. Panics on division by zero.
    pub fn div_euclid(&self, rhs: impl Into<Self>) -> Self {
        Self(self.0.div_euclid(&rhs.into().0))
    }
    /// Nonnegative Euclidean remainder. Panics on division by zero.
    pub fn rem_euclid(&self, rhs: impl Into<Self>) -> Self {
        Self(self.0.rem_euclid(&rhs.into().0))
    }
    pub fn div_floor(&self, rhs: impl Into<Self>) -> Self {
        Self(self.0.div_floor(&rhs.into().0))
    }
    pub fn div_ceil(&self, rhs: impl Into<Self>) -> Self {
        Self(self.0.div_ceil(&rhs.into().0))
    }
    /// Rounds toward the next multiple in the direction of the divisor.
    /// Panics for a zero divisor.
    pub fn next_multiple_of(&self, rhs: impl Into<Self>) -> Self {
        Self(self.0.next_multiple_of(&rhs.into().0))
    }
    pub fn checked_next_multiple_of(&self, rhs: impl Into<Self>) -> Option<Self> {
        let rhs = rhs.into();
        (!rhs.0.is_zero()).then(|| self.next_multiple_of(rhs))
    }
    pub fn is_multiple_of(&self, rhs: impl Into<Self>) -> bool {
        self.0.is_multiple_of(&rhs.into().0)
    }

    /// Returns the largest `k` for which `2^k` divides this integer.
    /// Returns `None` for zero, which is divisible by every power of two.
    pub fn trailing_zeros(&self) -> Option<nat> {
        self.0.trailing_zeros().map(nat::from)
    }

    /// Counts consecutive low one bits: the largest `k` for which `2^k`
    /// divides `self + 1`. Returns `None` for `-1`.
    pub fn trailing_ones(&self) -> Option<nat> {
        (self + 1u8).trailing_zeros()
    }

    pub fn is_power_of_two(&self) -> bool {
        self.is_positive() && self.0.trailing_zeros() == Some(self.0.bits() - 1)
    }

    /// Smallest positive power of two greater than or equal to this integer.
    pub fn next_power_of_two(&self) -> Self {
        if self <= &Self::from(1) {
            return Self::from(1);
        }
        Self(BigInt::one() << (&self.0 - 1u8).bits())
    }

    /// Largest natural exponent `e` for which `base.pow(e) <= self`.
    /// Panics if the value is nonpositive or the base is less than two.
    pub fn ilog(&self, base: impl Into<Self>) -> nat {
        self.checked_ilog(base)
            .expect("ilog requires a positive value and a base of at least two")
    }
    pub fn ilog2(&self) -> nat {
        self.checked_ilog2()
            .expect("ilog2 requires a positive value")
    }
    pub fn ilog10(&self) -> nat {
        self.ilog(10)
    }
    pub fn checked_ilog2(&self) -> Option<nat> {
        self.is_positive().then(|| nat::from(self.0.bits() - 1))
    }
    pub fn checked_ilog10(&self) -> Option<nat> {
        self.checked_ilog(10)
    }

    pub fn checked_ilog(&self, base: impl Into<Self>) -> Option<nat> {
        let mut power = base.into().0;
        if !self.is_positive() || power <= BigInt::one() {
            return None;
        }
        if power == BigInt::from(2) {
            return self.checked_ilog2();
        }

        // Build base^(2^i), then recover the bits of the exponent from high to low.
        let mut powers = Vec::new();
        while power <= self.0 {
            let square = &power * &power;
            powers.push(power);
            power = square;
        }
        let mut remaining = self.0.clone();
        let mut exponent = 0;
        for (i, power) in powers.iter().enumerate().rev() {
            if remaining >= *power {
                remaining /= power;
                exponent |= 1u64 << i;
            }
        }
        Some(nat::from(exponent))
    }

    /// Parses an optionally signed integer in base 2 through 36.
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, num_bigint::ParseBigIntError> {
        use num_traits::Num;
        // BigInt accepts internal underscores. Primitive parsers reject them.
        let input = s.find('_').map_or(s, |index| &s[index..]);
        BigInt::from_str_radix(input, radix).map(int)
    }
}
