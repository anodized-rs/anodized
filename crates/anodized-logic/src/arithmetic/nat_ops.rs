use super::shared_ops::{binary_op, primitive_lhs, shift_op};
use super::{NatOperand, int, nat};

#[cfg(feature = "alloc")]
use super::shared_ops::{left_count, right_count};

use core::ops::*;

macro_rules! natural_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        binary_op!(
            nat,
            NatOperand,
            as_nat,
            $trait,
            $method,
            $assign,
            $assign_method
        );
    };
}

natural_op!(Add, add, AddAssign, add_assign);
natural_op!(Mul, mul, MulAssign, mul_assign);
natural_op!(Div, div, DivAssign, div_assign);
natural_op!(Rem, rem, RemAssign, rem_assign);
natural_op!(BitAnd, bitand, BitAndAssign, bitand_assign);
natural_op!(BitOr, bitor, BitOrAssign, bitor_assign);
natural_op!(BitXor, bitxor, BitXorAssign, bitxor_assign);

impl<R: NatOperand> Sub<R> for nat {
    type Output = int;
    fn sub(self, rhs: R) -> int {
        eval! { int::from(self) - int::from(rhs.as_nat().into_owned()) }
    }
}

impl<R: NatOperand> Sub<R> for &nat {
    type Output = int;
    fn sub(self, rhs: R) -> int {
        eval! { int::from(self) - int::from(rhs.as_nat().into_owned()) }
    }
}

impl Neg for nat {
    type Output = int;
    fn neg(self) -> int {
        -int::from(self)
    }
}

impl Neg for &nat {
    type Output = int;
    fn neg(self) -> int {
        -int::from(self)
    }
}

impl Not for nat {
    type Output = int;
    fn not(self) -> int {
        !int::from(self)
    }
}

impl Not for &nat {
    type Output = int;
    fn not(self) -> int {
        !int::from(self)
    }
}

shift_op!(nat, Shl, shl, ShlAssign, shl_assign, left_count);
shift_op!(nat, Shr, shr, ShrAssign, shr_assign, right_count);

macro_rules! primitive_natural_ops {
    ($($trait:ident, $method:ident, $result:ident);+) => {$(
        primitive_lhs!($trait, $method, nat, nat, $result;
            u8, u16, u32, u64, u128, usize, &u8, &u16, &u32, &u64, &u128, &usize);
    )+};
}

primitive_natural_ops!(Add, add, nat; Sub, sub, int; Mul, mul, nat; Div, div, nat;
    Rem, rem, nat; BitAnd, bitand, nat; BitOr, bitor, nat; BitXor, bitxor, nat;
    Shl, shl, nat; Shr, shr, nat);

impl<T: NatOperand> core::iter::Sum<T> for nat {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
        eval! { iter.fold(nat::from(0u8), |sum, item| sum + item) }
    }
}

impl<T: NatOperand> core::iter::Product<T> for nat {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self {
        eval! { iter.fold(nat::from(1u8), |product, item| product * item) }
    }
}
