//! Exact arithmetic for specifications.

mod int_compat;
mod int_methods;
mod int_ops;
mod nat_compat;
mod nat_methods;
mod nat_ops;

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

/// An operand that can always be represented as an integer.
/// Implemented for `int`, `nat`, all primitive integers, and references to them.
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
