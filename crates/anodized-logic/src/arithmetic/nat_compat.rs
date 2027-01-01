use super::{AsNat, NatOperand, OutOfRangeError, ParseError, int, nat};
use core::cmp::Ordering;

#[cfg(feature = "alloc")]
use super::AsInt;

#[cfg(feature = "alloc")]
use num_bigint::BigUint;

impl NatOperand for nat {}

impl AsNat for nat {
    #[cfg(feature = "alloc")]
    fn as_nat(&self) -> alloc::borrow::Cow<'_, nat> {
        alloc::borrow::Cow::Borrowed(self)
    }
}

impl<T: NatOperand + ?Sized> NatOperand for &T {}

impl<T: NatOperand + ?Sized> AsNat for &T {
    #[cfg(feature = "alloc")]
    fn as_nat(&self) -> alloc::borrow::Cow<'_, nat> {
        T::as_nat(self)
    }
}

impl From<&nat> for nat {
    fn from(value: &nat) -> Self {
        value.clone()
    }
}

impl From<bool> for nat {
    /// Converts `false` to zero and `true` to one.
    fn from(value: bool) -> Self {
        eval! { Self(BigUint::from(value)) }
    }
}

macro_rules! to_primitives {
    ($($ty:ty),+) => {$(
        impl TryFrom<nat> for $ty {
            type Error = OutOfRangeError;
            fn try_from(value: nat) -> Result<Self, Self::Error> {
                eval! { value.0.try_into().map_err(|_| OutOfRangeError) }
            }
        }

        impl TryFrom<&nat> for $ty {
            type Error = OutOfRangeError;
            fn try_from(value: &nat) -> Result<Self, Self::Error> {
                eval! { (&value.0).try_into().map_err(|_| OutOfRangeError) }
            }
        }
    )+};
}

to_primitives!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

macro_rules! unsigned_conversions {
    ($($ty:ty),+) => {$(
        impl From<$ty> for nat {
            fn from(value: $ty) -> Self { eval! { Self(BigUint::from(value)) } }
        }

        impl From<&$ty> for nat {
            fn from(value: &$ty) -> Self { Self::from(*value) }
        }

        impl NatOperand for $ty {}

        impl AsNat for $ty {
            #[cfg(feature = "alloc")]
            fn as_nat(&self) -> alloc::borrow::Cow<'_, nat> {
                alloc::borrow::Cow::Owned(nat::from(*self))
            }
        }
    )+};
}

unsigned_conversions!(u8, u16, u32, u64, u128, usize);

macro_rules! signed_conversions {
    ($($ty:ty),+) => {$(
        impl TryFrom<$ty> for nat {
            type Error = OutOfRangeError;
            fn try_from(value: $ty) -> Result<Self, Self::Error> {
                eval! { BigUint::try_from(value).map(Self).map_err(|_| OutOfRangeError) }
            }
        }

        impl TryFrom<&$ty> for nat {
            type Error = OutOfRangeError;
            fn try_from(value: &$ty) -> Result<Self, Self::Error> { Self::try_from(*value) }
        }
    )+};
}

signed_conversions!(i8, i16, i32, i64, i128, isize);

#[cfg(feature = "alloc")]
fn cmp_integer(lhs: &nat, rhs: &int) -> Ordering {
    if rhs.is_negative() {
        Ordering::Greater
    } else {
        lhs.0.cmp(rhs.0.magnitude())
    }
}

macro_rules! integer_comparisons {
    ($($ty:ty),+) => {$(
        impl PartialEq<$ty> for nat {
            fn eq(&self, rhs: &$ty) -> bool {
                eval! { cmp_integer(self, &rhs.as_int()).is_eq() }
            }
        }

        impl PartialOrd<$ty> for nat {
            fn partial_cmp(&self, rhs: &$ty) -> Option<Ordering> {
                eval! { Some(cmp_integer(self, &rhs.as_int())) }
            }
        }

        impl PartialEq<nat> for $ty {
            fn eq(&self, rhs: &nat) -> bool {
                rhs == self
            }
        }

        impl PartialOrd<nat> for $ty {
            fn partial_cmp(&self, rhs: &nat) -> Option<Ordering> {
                rhs.partial_cmp(self).map(Ordering::reverse)
            }
        }
    )+};
}

integer_comparisons!(
    int, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl TryFrom<int> for nat {
    type Error = OutOfRangeError;
    fn try_from(value: int) -> Result<Self, Self::Error> {
        eval! {
            BigUint::try_from(value.0)
                .map(Self)
                .map_err(|_| OutOfRangeError)
        }
    }
}

impl TryFrom<&int> for nat {
    type Error = OutOfRangeError;
    fn try_from(value: &int) -> Result<Self, Self::Error> {
        eval! {
            BigUint::try_from(&value.0)
                .map(Self)
                .map_err(|_| OutOfRangeError)
        }
    }
}

impl core::str::FromStr for nat {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_radix(s, 10)
    }
}
