use super::{NatOperand, int, nat};
use num_bigint::{BigInt, BigUint, TryFromBigIntError};
use std::borrow::Cow;

impl NatOperand for nat {
    fn as_nat(&self) -> Cow<'_, nat> {
        Cow::Borrowed(self)
    }
}

impl<T: NatOperand + ?Sized> NatOperand for &T {
    fn as_nat(&self) -> Cow<'_, nat> {
        T::as_nat(self)
    }
}

macro_rules! unsigned_conversions {
    ($($ty:ty),+) => {$(
        impl From<$ty> for nat {
            fn from(value: $ty) -> Self { Self(BigUint::from(value)) }
        }

        impl From<&$ty> for nat {
            fn from(value: &$ty) -> Self { Self::from(*value) }
        }

        impl NatOperand for $ty {
            fn as_nat(&self) -> Cow<'_, nat> { Cow::Owned(nat::from(*self)) }
        }
    )+};
}

unsigned_conversions!(u8, u16, u32, u64, u128, usize);

macro_rules! signed_conversions {
    ($($ty:ty),+) => {$(
        impl TryFrom<$ty> for nat {
            type Error = TryFromBigIntError<()>;
            fn try_from(value: $ty) -> Result<Self, Self::Error> {
                BigUint::try_from(value).map(Self)
            }
        }

        impl TryFrom<&$ty> for nat {
            type Error = TryFromBigIntError<()>;
            fn try_from(value: &$ty) -> Result<Self, Self::Error> { Self::try_from(*value) }
        }
    )+};
}

signed_conversions!(i8, i16, i32, i64, i128, isize);

impl TryFrom<int> for nat {
    type Error = TryFromBigIntError<BigInt>;
    fn try_from(value: int) -> Result<Self, Self::Error> {
        BigUint::try_from(value.0).map(Self)
    }
}

impl TryFrom<&int> for nat {
    type Error = TryFromBigIntError<()>;
    fn try_from(value: &int) -> Result<Self, Self::Error> {
        BigUint::try_from(&value.0).map(Self)
    }
}

impl core::str::FromStr for nat {
    type Err = num_bigint::ParseBigIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_radix(s, 10)
    }
}
