use super::{IntOperand, NatOperand, int, nat};
use num_integer::Integer;
use num_traits::{CheckedEuclid, Euclid, Signed, Zero};

impl int {
    /// Raises this integer to a nonnegative power. The zeroth power is one, including `0^0`.
    /// Use an unsigned literal such as `3u8`, a [`nat`], or a reference to either.
    /// Convert signed inputs explicitly with [`nat::try_from`].
    ///
    /// ```compile_fail
    /// use anodized_logic::arithmetic::int;
    /// let _ = int::from(2).pow(-1i32);
    /// ```
    pub fn pow(&self, exp: impl NatOperand) -> Self {
        Self(num_traits::Pow::pow(&self.0, &exp.as_nat().0))
    }
    /// Absolute value in the signed integer type.
    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }
    /// Absolute value as a natural number.
    pub fn unsigned_abs(&self) -> nat {
        nat(self.0.magnitude().clone())
    }
    /// The distance between the operands, `|self - rhs|`.
    pub fn abs_diff(&self, rhs: impl IntOperand) -> nat {
        nat((self - rhs).0.into_parts().1)
    }
    /// Returns -1, 0, or 1 according to the sign of this integer.
    pub fn signum(&self) -> Self {
        Self(self.0.signum())
    }
    /// Whether this integer is strictly greater than zero.
    pub fn is_positive(&self) -> bool {
        self.0.is_positive()
    }
    /// Whether this integer is strictly less than zero.
    pub fn is_negative(&self) -> bool {
        self.0.is_negative()
    }
    /// Arithmetic mean rounded toward zero.
    pub fn midpoint(&self, rhs: impl IntOperand) -> Self {
        (self + rhs) / 2
    }

    /// Floor of the square root. Panics for negative integers.
    pub fn isqrt(&self) -> nat {
        self.checked_isqrt()
            .expect("isqrt requires a nonnegative integer")
    }
    /// Largest natural `r` with `r^2 <= self`, or `None` for a negative integer.
    pub fn checked_isqrt(&self) -> Option<nat> {
        (!self.is_negative()).then(|| nat(self.0.magnitude().sqrt()))
    }

    /// Truncating division. Returns `None` for a zero divisor.
    pub fn checked_div(&self, rhs: impl IntOperand) -> Option<Self> {
        self.0.checked_div(&rhs.as_int().0).map(Self)
    }

    /// Truncating remainder. Returns `None` for a zero divisor.
    pub fn checked_rem(&self, rhs: impl IntOperand) -> Option<Self> {
        let rhs = rhs.as_int();
        (!rhs.0.is_zero()).then(|| self % rhs.as_ref())
    }

    /// Euclidean quotient. Returns `None` for a zero divisor.
    pub fn checked_div_euclid(&self, rhs: impl IntOperand) -> Option<Self> {
        self.0.checked_div_euclid(&rhs.as_int().0).map(Self)
    }

    /// Euclidean remainder. Returns `None` for a zero divisor.
    pub fn checked_rem_euclid(&self, rhs: impl IntOperand) -> Option<nat> {
        self.0
            .checked_rem_euclid(&rhs.as_int().0)
            .map(|r| nat(r.into_parts().1))
    }

    /// Unique quotient `q` such that `0 <= self - q * rhs < |rhs|`. Panics for zero `rhs`.
    pub fn div_euclid(&self, rhs: impl IntOperand) -> Self {
        Self(self.0.div_euclid(&rhs.as_int().0))
    }
    /// Nonnegative Euclidean remainder. Panics on division by zero.
    pub fn rem_euclid(&self, rhs: impl IntOperand) -> nat {
        self.checked_rem_euclid(rhs)
            .expect("Euclidean remainder requires a nonzero divisor")
    }
    /// Floor of the exact quotient. Panics for a zero divisor.
    pub fn div_floor(&self, rhs: impl IntOperand) -> Self {
        Self(self.0.div_floor(&rhs.as_int().0))
    }
    /// Ceiling of the exact quotient. Panics for a zero divisor.
    pub fn div_ceil(&self, rhs: impl IntOperand) -> Self {
        Self(self.0.div_ceil(&rhs.as_int().0))
    }
    /// Returns `self.div_ceil(rhs) * rhs`, including when `rhs` is negative.
    /// Panics for a zero divisor.
    pub fn next_multiple_of(&self, rhs: impl IntOperand) -> Self {
        Self(self.0.next_multiple_of(&rhs.as_int().0))
    }
    /// Returns `self.div_ceil(rhs) * rhs`, or `None` for a zero divisor.
    pub fn checked_next_multiple_of(&self, rhs: impl IntOperand) -> Option<Self> {
        let rhs = rhs.as_int();
        (!rhs.0.is_zero()).then(|| self.next_multiple_of(rhs.as_ref()))
    }
    /// Whether there is an integer `k` with `self = k * rhs`. Only zero is a multiple of zero.
    pub fn is_multiple_of(&self, rhs: impl IntOperand) -> bool {
        self.0.is_multiple_of(&rhs.as_int().0)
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

    /// Whether this integer equals `2^k` for some natural number `k`.
    pub fn is_power_of_two(&self) -> bool {
        self.is_positive() && self.0.trailing_zeros() == Some(self.0.bits() - 1)
    }

    /// Smallest positive power of two greater than or equal to this integer.
    pub fn next_power_of_two(&self) -> nat {
        if self.is_negative() {
            return nat::from(1u8);
        }
        self.unsigned_abs().next_power_of_two()
    }

    /// Largest natural exponent `e` for which `base^e <= self`.
    /// Panics if the value is nonpositive or the base is less than two.
    pub fn ilog(&self, base: impl IntOperand) -> nat {
        self.checked_ilog(base)
            .expect("ilog requires a positive value and a base of at least two")
    }
    /// Floor of the base-two logarithm. Panics for nonpositive inputs.
    pub fn ilog2(&self) -> nat {
        self.checked_ilog2()
            .expect("ilog2 requires a positive value")
    }
    /// Floor of the base-ten logarithm. Panics for nonpositive inputs.
    pub fn ilog10(&self) -> nat {
        self.ilog(10)
    }
    /// Floor of the base-two logarithm, or `None` for nonpositive inputs.
    pub fn checked_ilog2(&self) -> Option<nat> {
        self.is_positive().then(|| nat::from(self.0.bits() - 1))
    }
    /// Floor of the base-ten logarithm, or `None` for nonpositive inputs.
    pub fn checked_ilog10(&self) -> Option<nat> {
        self.checked_ilog(10)
    }

    /// Floor of the logarithm, or `None` when `self <= 0` or `base < 2`.
    pub fn checked_ilog(&self, base: impl IntOperand) -> Option<nat> {
        let base = base.as_int();
        if self.is_negative() || base.is_negative() {
            return None;
        }
        super::nat_methods::checked_ilog(self.0.magnitude(), base.0.magnitude())
    }

    /// Parses an optional sign and one or more ASCII digits in the given base.
    /// Invalid digits or syntax return an error. Panics for radices outside 2 through 36.
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, num_bigint::ParseBigIntError> {
        super::parse_integer(s, radix).map(Self)
    }
}
