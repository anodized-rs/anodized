//! Exact arithmetic for specifications over the integers ([`int`]) and natural numbers ([`nat`]).
//!
//! A successful evaluation denotes the exact mathematical result. Executable
//! specifications may panic when a result exceeds the implementation's capacity.
//! Checked methods document their mathematical domain through `Option`.
//!
//! Integer division `a / b` rounds toward zero and `a % b = a - (a / b) * b`.
//! Both operators panic for a zero divisor. For a nonnegative count `k`,
//! `a << k` denotes multiplication by `2^k` and `a >> k` denotes floor division
//! by `2^k`. Both shifts require non-negative (i.e. unsigned) counts.
//!
//! Signed bitwise operators act on the infinite sign-extended binary expansion:
//! bit `k` is the Euclidean remainder of `a.div_floor(2^k)` modulo two.
//! AND, OR, and XOR act bit by bit, and `!a = -1 - a`.
//!
//! Arithmetic and bitwise operators on [`nat`] accept another [`nat`] or an
//! unsigned primitive on either side. Use `int::from(n)` for signed arithmetic.
//!
//! Equality and ordering compare the mathematical values across signedness.
//! Addition, multiplication, division, remainder, AND, OR, and XOR preserve
//! the unbounded operand's type.
//!
//! Subtraction, negation, and complement return [`int`] for either domain.
//! Shifts preserve the sign domain of the base. An unsigned primitive base
//! with a [`nat`] count widens to [`nat`]. An [`int`] base takes an unsigned
//! primitive count.
//!
//! Assignment operators require a result in the domain of the left operand.
//! For example, `n -= m` is unavailable for natural numbers because
//! `n - m` can be negative.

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
///
/// Division and remainder by a positive natural number return the natural
/// quotient and remainder. Both operators panic for a zero divisor.
/// Use unsigned primitive operands for arithmetic, as in `3u8 * n + 1u8`.
/// Use `int::from(n)` to opt into signed arithmetic. Equality and ordering
/// accept [`int`] and all primitive integers on either side, as in `n > 0`.
///
/// ```compile_fail
/// use anodized_logic::arithmetic::nat;
/// let _ = nat::from(2u8) + 1i32;
/// ```
///
/// ```compile_fail
/// use anodized_logic::arithmetic::{int, nat};
/// let _ = int::from(-1) + nat::from(2u8);
/// ```
#[allow(non_camel_case_types)]
#[derive(Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct nat(num_bigint::BigUint);

/// An operand for signed integer arithmetic.
/// Implemented for `int`, all primitive integers, and references to them.
pub trait IntOperand {
    /// Borrows an existing integer or converts the operand to one.
    fn as_int(&self) -> std::borrow::Cow<'_, int>;
}

/// An operand that can always be represented as a natural number (i.e. non-negative integer).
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
