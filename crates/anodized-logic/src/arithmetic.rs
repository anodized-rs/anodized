//! Exact arithmetic of integers ([`int`]) and natural numbers ([`nat`]) to use in specs.
//!
//! You can use [`int`] and [`nat`] in specifications for static analysis with or without `alloc`.
//! Arithmetic expressions have the same abstract semantics, independently of the `alloc` feature.
//!
//! The `alloc` feature is enabled by default. Without it, attempting to evaluate [`int`]
//! or [`nat`] expressions at runtime panics.
//!
//! Runtime behavior is best-effort: evaluation must panic or abort outside the implementation's
//! limits.
//!
//! The result of a successful evaluation must agree with the abstract semantics.
//!
//! Results agree with Rust's built-in integers whenever the primitive result is independent
//! of bit width and overflow.
//!
//! Integer division `a / b` rounds toward zero and `a % b = a - (a / b) * b`, just like Rust's.
//!
//! Operators that yield a number preserve the type of the unbounded operand, except that
//! subtraction, negation, and complement on [`nat`] yield [`int`].
//!
//! A [`nat`] can be combined only with unsigned operands in numeric expressions.
//! Equality and ordering allow mixing signed and unsigned operands in either order.
//!
//! Signed bitwise operators use sign extension to every bit position. Bit `k` is the Euclidean
//! remainder of `a.div_floor(2^k)` modulo two. AND, OR, and XOR act bit by bit, and `!a = -1 - a`.
//!
//! Assignment operators require a result in the domain of the left operand.
//! For example, `n -= m` is unavailable for `nat` because `n - m` may be negative.

// Without alloc, the operands in the shared signatures go unused.
#![cfg_attr(not(feature = "alloc"), allow(unused_variables))]

use core::fmt;

#[cfg(feature = "alloc")]
mod repr {
    pub type Int = num_bigint::BigInt;
    pub type Nat = num_bigint::BigUint;
}

#[cfg(not(feature = "alloc"))]
mod repr {
    pub type Int = core::convert::Infallible;
    pub type Nat = core::convert::Infallible;
}

// Keep signatures and trait impls shared, compiling only the evaluation code conditionally.
macro_rules! eval {
    ($expr:expr) => {{
        #[cfg(feature = "alloc")]
        {
            $expr
        }
        #[cfg(not(feature = "alloc"))]
        panic!("evaluation with `int` or `nat` requires the `alloc` feature")
    }};
}

mod int_compat;
mod int_methods;
mod int_ops;
mod nat_compat;
mod nat_methods;
mod nat_ops;
mod shared_ops;

/// Marker implemented for the built-in signed and unsigned integer types.
pub trait Primitive: Copy {}

/// An arbitrary-precision signed integer.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct int(repr::Int);

/// An arbitrary-precision nonnegative integer, including zero.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct nat(repr::Nat);

// These supertraits are kept private because they depend on the `alloc` feature.
trait AsInt {
    #[cfg(feature = "alloc")]
    fn as_int(&self) -> alloc::borrow::Cow<'_, int>;
}
trait AsNat {
    #[cfg(feature = "alloc")]
    fn as_nat(&self) -> alloc::borrow::Cow<'_, nat>;
}

/// An operand for signed integer arithmetic.
///
/// This sealed trait is implemented for `int`, all primitive integers, and references to them.
#[allow(private_bounds)]
pub trait IntOperand: AsInt {}

/// An operand that can always be represented as a natural number.
///
/// This sealed trait is implemented for `nat`, all unsigned primitive integers, and references to them.
#[allow(private_bounds)]
pub trait NatOperand: AsNat {}

/// An error parsing an [`int`] or [`nat`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(&'static str);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl core::error::Error for ParseError {}

/// An integer conversion failed because the value is outside the target type's range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutOfRangeError;

impl fmt::Display for OutOfRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("integer out of range for target type")
    }
}

impl core::error::Error for OutOfRangeError {}

#[cfg(feature = "alloc")]
fn parse_integer<T: num_traits::Num>(s: &str, radix: u32) -> Result<T, ParseError> {
    // num-bigint accepts internal underscores. Primitive parsers reject them.
    let input = s.find('_').map_or(s, |index| &s[index..]);
    T::from_str_radix(input, radix).map_err(|_| {
        if s.is_empty() {
            ParseError("cannot parse integer from empty string")
        } else {
            ParseError("invalid digit found in string")
        }
    })
}

macro_rules! format_integer {
    ($ty:ident; $($fmt:ident),+) => {$(
        impl core::fmt::$fmt for $ty {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                eval!(core::fmt::$fmt::fmt(&self.0, f))
            }
        }
    )+}
}

format_integer!(int; Display, Binary, Octal, LowerHex, UpperHex);
format_integer!(nat; Display, Binary, Octal, LowerHex, UpperHex);
