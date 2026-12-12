use super::{IntOperand, Primitive, int, nat};
use core::cmp::Ordering;
use num_bigint::{BigInt, TryFromBigIntError};
use std::borrow::Cow;

impl IntOperand for int {
    fn as_int(&self) -> Cow<'_, int> {
        Cow::Borrowed(self)
    }
}

impl IntOperand for nat {
    fn as_int(&self) -> Cow<'_, int> {
        Cow::Owned(int::from(self))
    }
}

impl<T: IntOperand + ?Sized> IntOperand for &T {
    fn as_int(&self) -> Cow<'_, int> {
        T::as_int(self)
    }
}

impl From<&int> for int {
    fn from(value: &int) -> Self {
        value.clone()
    }
}

impl From<bool> for int {
    /// Converts `false` to zero and `true` to one.
    fn from(value: bool) -> Self {
        Self(BigInt::from(value))
    }
}

macro_rules! primitives {
    ($($ty:ty),+) => {$(
        impl Primitive for $ty {}

        impl IntOperand for $ty {
            fn as_int(&self) -> Cow<'_, int> { Cow::Owned(int::from(*self)) }
        }

        impl From<$ty> for int {
            fn from(value: $ty) -> Self { int(BigInt::from(value)) }
        }

        impl From<&$ty> for int {
            fn from(value: &$ty) -> Self { int::from(*value) }
        }

        impl TryFrom<int> for $ty {
            type Error = TryFromBigIntError<BigInt>;
            fn try_from(value: int) -> Result<Self, Self::Error> { value.0.try_into() }
        }

        impl TryFrom<&int> for $ty {
            type Error = TryFromBigIntError<()>;
            fn try_from(value: &int) -> Result<Self, Self::Error> { (&value.0).try_into() }
        }

        impl PartialEq<$ty> for int {
            fn eq(&self, rhs: &$ty) -> bool { self.0 == BigInt::from(*rhs) }
        }

        impl PartialEq<int> for $ty {
            fn eq(&self, rhs: &int) -> bool { rhs == self }
        }

        impl PartialOrd<$ty> for int {
            fn partial_cmp(&self, rhs: &$ty) -> Option<Ordering> { Some(self.0.cmp(&BigInt::from(*rhs))) }
        }

        impl PartialOrd<int> for $ty {
            fn partial_cmp(&self, rhs: &int) -> Option<Ordering> { rhs.partial_cmp(self).map(Ordering::reverse) }
        }
    )+}
}

primitives!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl From<nat> for int {
    fn from(value: nat) -> Self {
        Self(value.0.into())
    }
}

impl From<&nat> for int {
    fn from(value: &nat) -> Self {
        Self(value.0.clone().into())
    }
}

impl core::str::FromStr for int {
    type Err = num_bigint::ParseBigIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_radix(s, 10)
    }
}

macro_rules! format_int {
    ($($fmt:ident),+) => {$(
        impl core::fmt::$fmt for int {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::$fmt::fmt(&self.0, f)
            }
        }
    )+}
}

format_int!(Display, Binary, Octal, LowerHex, UpperHex);
