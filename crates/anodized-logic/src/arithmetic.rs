//! Exact arithmetic of integers ([`int`]) and natural numbers ([`nat`]) to use in specs.
//!
//! Runtime behavior is best-effort: evaluation must panic or abort outside the implementation's
//! limits.
//!
//! The result of a successful evaluation must agree with the abstract semantics.
//!
//! Both `int` and `nat` must agree with the semantics of Rust's built-in integral types. Results
//! must agree with Rust’s built-in integers whenever the primitive result is independent of bit
//! width and overflow.
//!
//! Integer division `a / b` rounds toward zero and `a % b = a - (a / b) * b`, just like Rust's.
//!
//! Operators that yield a number preserve the type of the unbounded operand, except that
//! subtraction, negation, and complement on [`nat`] yield [`int`].
//!
//! A [`nat`] can be combined only with unsigned operands in numeric expressions.
//! Equality and ordering allow mixing signed and unsigned operands in either order.
//!
//! Signed bitwise operators act on the (potentially infinite) sign-extended binary expansion:
//! bit `k` is the Euclidean remainder of `a.div_floor(2^k)` modulo two.
//! AND, OR, and XOR act bit by bit, and `!a = -1 - a`.
//!
//! Assignment operators require a result in the domain of the left operand.
//! For example, `n -= m` is unavailable for `nat` because `n - m` may be negative.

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
#[derive(Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct int(num_bigint::BigInt);

/// An arbitrary-precision nonnegative integer, including zero.
#[allow(non_camel_case_types)]
#[derive(Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct nat(num_bigint::BigUint);

/// An operand for signed integer arithmetic.
///
/// Implemented for `int`, all primitive integers, and references to them.
pub trait IntOperand {
    /// Borrows an existing integer or converts the operand to one.
    fn as_int(&self) -> std::borrow::Cow<'_, int>;
}

/// An operand that can always be represented as a natural number (i.e. non-negative integer).
///
/// Implemented for `nat`, all unsigned primitive integers, and references to them.
pub trait NatOperand {
    /// Borrows an existing natural number or converts an unsigned value.
    fn as_nat(&self) -> std::borrow::Cow<'_, nat>;
}

fn parse_integer<T: num_traits::Num>(s: &str, radix: u32) -> Result<T, T::FromStrRadixErr> {
    // num-bigint accepts internal underscores. Primitive parsers reject them.
    let input = s.find('_').map_or(s, |index| &s[index..]);
    T::from_str_radix(input, radix)
}

macro_rules! format_integer {
    ($ty:ident; $($fmt:ident),+) => {$(
        impl core::fmt::$fmt for $ty {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::$fmt::fmt(&self.0, f)
            }
        }
    )+}
}

format_integer!(int; Display, Binary, Octal, LowerHex, UpperHex);
format_integer!(nat; Display, Binary, Octal, LowerHex, UpperHex);
