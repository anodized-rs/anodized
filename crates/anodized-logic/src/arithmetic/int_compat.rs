use super::{AsInt, IntOperand, OutOfRangeError, ParseError, Primitive, int, nat};
use core::cmp::Ordering;
use num_bigint::BigInt;

impl IntOperand for int {}

impl AsInt for int {
    fn as_int(&self) -> alloc::borrow::Cow<'_, int> {
        alloc::borrow::Cow::Borrowed(self)
    }
}

impl<T: IntOperand + ?Sized> IntOperand for &T {}

impl<T: IntOperand + ?Sized> AsInt for &T {
    fn as_int(&self) -> alloc::borrow::Cow<'_, int> {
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

        impl IntOperand for $ty {}

        impl AsInt for $ty {
            fn as_int(&self) -> alloc::borrow::Cow<'_, int> {
                alloc::borrow::Cow::Owned(int::from(*self))
            }
        }

        impl From<$ty> for int {
            fn from(value: $ty) -> Self { int(BigInt::from(value)) }
        }

        impl From<&$ty> for int {
            fn from(value: &$ty) -> Self { int::from(*value) }
        }

        impl TryFrom<int> for $ty {
            type Error = OutOfRangeError;
            fn try_from(value: int) -> Result<Self, Self::Error> {
                value.0.try_into().map_err(|_| OutOfRangeError)
            }
        }

        impl TryFrom<&int> for $ty {
            type Error = OutOfRangeError;
            fn try_from(value: &int) -> Result<Self, Self::Error> {
                (&value.0).try_into().map_err(|_| OutOfRangeError)
            }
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
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_radix(s, 10)
    }
}
