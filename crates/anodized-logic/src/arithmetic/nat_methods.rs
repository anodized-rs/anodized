use super::{NatOperand, ParseError, nat};

#[cfg(feature = "alloc")]
use num_bigint::BigUint;

#[cfg(feature = "alloc")]
use num_integer::Integer;

#[cfg(feature = "alloc")]
use num_traits::{CheckedDiv, One, Zero};

impl nat {
    /// Parses an optional plus sign and one or more ASCII digits in the given base.
    /// Underscores after the first digit are ignored.
    ///
    /// Invalid digits or syntax return an error. Panics for radices outside 2 through 36.
    pub fn from_str_radix(s: &str, radix: u32) -> Result<Self, ParseError> {
        eval! { super::parse_integer(s, radix).map(Self) }
    }

    /// Whether this natural number is strictly greater than zero.
    pub fn is_positive(&self) -> bool {
        eval! { !self.0.is_zero() }
    }

    /// Returns zero for zero and one for every positive natural number.
    pub fn signum(&self) -> Self {
        eval! { Self(BigUint::from(self.is_positive())) }
    }

    /// Absolute distance between two natural numbers.
    pub fn abs_diff(&self, rhs: impl NatOperand) -> Self {
        eval! {
            let rhs = rhs.as_nat();
            if self >= rhs.as_ref() {
                Self(&self.0 - &rhs.0)
            } else {
                Self(&rhs.0 - &self.0)
            }
        }
    }

    /// Arithmetic mean rounded down.
    pub fn midpoint(&self, rhs: impl NatOperand) -> Self {
        eval! { Self((&self.0 + &rhs.as_nat().0) >> 1u8) }
    }

    /// Returns the quotient, or `None` for a zero divisor.
    pub fn checked_div(&self, rhs: impl NatOperand) -> Option<Self> {
        eval! { self.0.checked_div(&rhs.as_nat().0).map(Self) }
    }

    /// Returns the remainder, or `None` for a zero divisor.
    pub fn checked_rem(&self, rhs: impl NatOperand) -> Option<Self> {
        eval! {
            let rhs = rhs.as_nat();
            (!rhs.0.is_zero()).then(|| Self(&self.0 % &rhs.0))
        }
    }

    /// Floor of the quotient. Panics for a zero divisor.
    pub fn div_euclid(&self, rhs: impl NatOperand) -> Self {
        eval! { Self(&self.0 / &rhs.as_nat().0) }
    }

    /// Floor of the quotient, or `None` for a zero divisor.
    pub fn checked_div_euclid(&self, rhs: impl NatOperand) -> Option<Self> {
        self.checked_div(rhs)
    }

    /// The unique `r < rhs` such that `self = q * rhs + r` for some natural `q`. Panics for zero `rhs`.
    pub fn rem_euclid(&self, rhs: impl NatOperand) -> Self {
        eval! { Self(&self.0 % &rhs.as_nat().0) }
    }

    /// Euclidean remainder, or `None` for a zero divisor.
    pub fn checked_rem_euclid(&self, rhs: impl NatOperand) -> Option<Self> {
        self.checked_rem(rhs)
    }

    /// Floor of the quotient. Panics for a zero divisor.
    pub fn div_floor(&self, rhs: impl NatOperand) -> Self {
        self.div_euclid(rhs)
    }

    /// Ceiling of the quotient. Panics for a zero divisor.
    pub fn div_ceil(&self, rhs: impl NatOperand) -> Self {
        eval! { Self(self.0.div_ceil(&rhs.as_nat().0)) }
    }

    /// Whether there is a natural `k` with `self = k * rhs`. Only zero is a multiple of zero.
    pub fn is_multiple_of(&self, rhs: impl NatOperand) -> bool {
        eval! { self.0.is_multiple_of(&rhs.as_nat().0) }
    }

    /// Smallest multiple of `rhs` greater than or equal to this value. Panics for zero `rhs`.
    pub fn next_multiple_of(&self, rhs: impl NatOperand) -> Self {
        eval! { Self(self.0.next_multiple_of(&rhs.as_nat().0)) }
    }

    /// Smallest multiple of `rhs` at least this large, or `None` for zero `rhs`.
    pub fn checked_next_multiple_of(&self, rhs: impl NatOperand) -> Option<Self> {
        eval! {
            let rhs = rhs.as_nat();
            (!rhs.0.is_zero()).then(|| self.next_multiple_of(rhs.as_ref()))
        }
    }

    /// Raises this natural number to a natural power. The zeroth power is one, including `0^0`.
    pub fn pow(&self, exp: impl NatOperand) -> Self {
        eval! { Self(num_traits::Pow::pow(&self.0, &exp.as_nat().0)) }
    }

    /// Whether this value equals `2^k` for some natural number `k`.
    pub fn is_power_of_two(&self) -> bool {
        eval! { self.is_positive() && self.0.trailing_zeros() == Some(self.0.bits() - 1) }
    }

    /// Smallest positive power of two greater than or equal to this value.
    pub fn next_power_of_two(&self) -> Self {
        eval! {
            if self.0.is_zero() {
                return Self::from(1u8);
            }
            Self(BigUint::one() << (&self.0 - 1u8).bits())
        }
    }

    /// Returns the unique natural number `r` such that `r^2 <= self < (r + 1)^2`.
    pub fn isqrt(&self) -> Self {
        eval! { Self(self.0.sqrt()) }
    }

    /// Largest natural exponent `e` for which `base^e <= self`.
    ///
    /// Panics for zero or a base less than two.
    pub fn ilog(&self, base: impl NatOperand) -> Self {
        self.checked_ilog(base)
            .expect("ilog requires a positive value and a base of at least two")
    }

    /// Floor of the logarithm, or `None` for zero or a base less than two.
    pub fn checked_ilog(&self, base: impl NatOperand) -> Option<Self> {
        eval! { checked_ilog(&self.0, &base.as_nat().0) }
    }

    /// Floor of the base-two logarithm. Panics for zero.
    pub fn ilog2(&self) -> Self {
        self.checked_ilog2()
            .expect("ilog2 requires a positive value")
    }

    /// Floor of the base-two logarithm, or `None` for zero.
    pub fn checked_ilog2(&self) -> Option<Self> {
        eval! { self.0.bits().checked_sub(1).map(Self::from) }
    }

    /// Floor of the base-ten logarithm. Panics for zero.
    pub fn ilog10(&self) -> Self {
        self.ilog(10u8)
    }

    /// Floor of the base-ten logarithm, or `None` for zero.
    pub fn checked_ilog10(&self) -> Option<Self> {
        self.checked_ilog(10u8)
    }

    /// Counts the one bits in the binary expansion.
    pub fn count_ones(&self) -> Self {
        eval! { Self::from(self.0.count_ones()) }
    }

    /// Counts consecutive one bits starting at the least significant bit.
    pub fn trailing_ones(&self) -> Self {
        eval! { Self::from(self.0.trailing_ones()) }
    }

    /// Counts zeros before the lowest set bit. Returns `None` for zero.
    pub fn trailing_zeros(&self) -> Option<Self> {
        eval! { self.0.trailing_zeros().map(Self::from) }
    }
}

#[cfg(feature = "alloc")]
fn checked_ilog(value: &BigUint, base: &BigUint) -> Option<nat> {
    if value.is_zero() || base.bits() < 2 {
        return None;
    }
    if *base == BigUint::from(2u8) {
        return Some(nat::from(value.bits() - 1));
    }

    // Build base^(2^i), then recover the bits of the exponent from high to low.
    let mut powers = alloc::vec::Vec::new();
    let mut power = base.clone();
    while &power <= value {
        let square = &power * &power;
        powers.push(power);
        power = square;
    }
    let mut remaining = value.clone();
    let mut exponent = BigUint::ZERO;
    for power in powers.iter().rev() {
        exponent <<= 1u8;
        if remaining >= *power {
            remaining /= power;
            exponent += 1u8;
        }
    }
    Some(nat(exponent))
}
