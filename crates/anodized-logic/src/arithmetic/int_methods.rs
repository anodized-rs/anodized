use super::{IntOperand, NatOperand, ParseError, int, nat};

#[cfg(feature = "alloc")]
use num_integer::Integer;

#[cfg(feature = "alloc")]
use num_traits::{CheckedEuclid, Euclid, Signed, Zero};

impl int {
    /// Parses an optional sign and one or more ASCII digits in the given base.
    /// Underscores after the first digit are ignored.
    ///
    /// Invalid digits or syntax return an error. Panics for radices outside 2 through 36.
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, ParseError> {
        eval! { super::parse_integer(s, radix).map(Self) }
    }

    /// Whether this integer is strictly greater than zero.
    pub fn is_positive(&self) -> bool {
        eval! { self.0.is_positive() }
    }

    /// Whether this integer is strictly less than zero.
    pub fn is_negative(&self) -> bool {
        eval! { self.0.is_negative() }
    }

    /// Returns -1, 0, or 1 according to the sign of this integer.
    pub fn signum(&self) -> Self {
        eval! { Self(self.0.signum()) }
    }

    /// Absolute value in the signed integer type.
    pub fn abs(&self) -> Self {
        eval! { Self(self.0.abs()) }
    }

    /// Absolute value as a natural number.
    pub fn unsigned_abs(&self) -> nat {
        eval! { nat(self.0.magnitude().clone()) }
    }

    /// The distance between the operands, `|self - rhs|`.
    pub fn abs_diff(&self, rhs: impl IntOperand) -> nat {
        eval! { nat((self - rhs).0.into_parts().1) }
    }

    /// Arithmetic mean rounded toward zero.
    pub fn midpoint(&self, rhs: impl IntOperand) -> Self {
        (self + rhs) / 2
    }

    /// Truncating division. Returns `None` for a zero divisor.
    pub fn checked_div(&self, rhs: impl IntOperand) -> Option<Self> {
        eval! { self.0.checked_div(&rhs.as_int().0).map(Self) }
    }

    /// Truncating remainder. Returns `None` for a zero divisor.
    pub fn checked_rem(&self, rhs: impl IntOperand) -> Option<Self> {
        eval! {
            let rhs = rhs.as_int();
            (!rhs.0.is_zero()).then(|| self % rhs.as_ref())
        }
    }

    /// Unique quotient `q` such that `0 <= self - q * rhs < |rhs|`. Panics for zero `rhs`.
    pub fn div_euclid(&self, rhs: impl IntOperand) -> Self {
        eval! { Self(self.0.div_euclid(&rhs.as_int().0)) }
    }

    /// Euclidean quotient. Returns `None` for a zero divisor.
    pub fn checked_div_euclid(&self, rhs: impl IntOperand) -> Option<Self> {
        eval! { self.0.checked_div_euclid(&rhs.as_int().0).map(Self) }
    }

    /// Nonnegative Euclidean remainder. Panics on division by zero.
    pub fn rem_euclid(&self, rhs: impl IntOperand) -> nat {
        self.checked_rem_euclid(rhs)
            .expect("Euclidean remainder requires a nonzero divisor")
    }

    /// Euclidean remainder. Returns `None` for a zero divisor.
    pub fn checked_rem_euclid(&self, rhs: impl IntOperand) -> Option<nat> {
        eval! {
            self.0
                .checked_rem_euclid(&rhs.as_int().0)
                .map(|r| nat(r.into_parts().1))
        }
    }

    /// Floor of the exact quotient. Panics for a zero divisor.
    pub fn div_floor(&self, rhs: impl IntOperand) -> Self {
        eval! { Self(self.0.div_floor(&rhs.as_int().0)) }
    }

    /// Ceiling of the exact quotient. Panics for a zero divisor.
    pub fn div_ceil(&self, rhs: impl IntOperand) -> Self {
        eval! { Self(self.0.div_ceil(&rhs.as_int().0)) }
    }

    /// Whether there is an integer `k` with `self = k * rhs`. Only zero is a multiple of zero.
    pub fn is_multiple_of(&self, rhs: impl IntOperand) -> bool {
        eval! { self.0.is_multiple_of(&rhs.as_int().0) }
    }

    /// Returns `self.div_ceil(rhs) * rhs`, including when `rhs` is negative.
    ///
    /// Panics for a zero divisor.
    pub fn next_multiple_of(&self, rhs: impl IntOperand) -> Self {
        eval! { Self(self.0.next_multiple_of(&rhs.as_int().0)) }
    }

    /// Returns `self.div_ceil(rhs) * rhs`, or `None` for a zero divisor.
    pub fn checked_next_multiple_of(&self, rhs: impl IntOperand) -> Option<Self> {
        eval! {
            let rhs = rhs.as_int();
            (!rhs.0.is_zero()).then(|| self.next_multiple_of(rhs.as_ref()))
        }
    }

    /// Raises this integer to a nonnegative power. The zeroth power is one, including `0^0`.
    ///
    /// Use an unsigned literal such as `3u8`, a [`nat`], or a reference to either.
    pub fn pow(&self, exp: impl NatOperand) -> Self {
        eval! { Self(num_traits::Pow::pow(&self.0, &exp.as_nat().0)) }
    }

    /// Whether this integer equals `2^k` for some natural number `k`.
    pub fn is_power_of_two(&self) -> bool {
        eval! { self.is_positive() && self.0.trailing_zeros() == Some(self.0.bits() - 1) }
    }

    /// Smallest positive power of two greater than or equal to this integer.
    pub fn next_power_of_two(&self) -> nat {
        if self.is_negative() {
            return nat::from(1u8);
        }
        self.unsigned_abs().next_power_of_two()
    }

    /// Counts consecutive low one bits: the largest `k` for which `2^k`
    /// divides `self + 1`. Returns `None` for `-1`.
    pub fn trailing_ones(&self) -> Option<nat> {
        eval! { (self + 1u8).trailing_zeros() }
    }

    /// Returns the largest `k` for which `2^k` divides this integer.
    /// Returns `None` for zero, which is divisible by every power of two.
    pub fn trailing_zeros(&self) -> Option<nat> {
        eval! { self.0.trailing_zeros().map(nat::from) }
    }
}
