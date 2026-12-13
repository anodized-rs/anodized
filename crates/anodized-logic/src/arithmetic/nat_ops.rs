use super::shared_ops::{
    binary_op, left_count, primitive_lhs, primitive_shifts, right_count, shift_op,
};
use super::{IntOperand, NatOperand, int, nat};
use core::ops::*;

// Promote to int before operating with a signed right operand.
macro_rules! signed_rhs {
    ($trait:ident, $method:ident; $($rhs:ty),+) => {$(
        impl $trait<$rhs> for nat {
            type Output = int;
            fn $method(self, rhs: $rhs) -> int { int::from(self).$method(rhs) }
        }

        impl $trait<$rhs> for &nat {
            type Output = int;
            fn $method(self, rhs: $rhs) -> int { int::from(self).$method(rhs) }
        }
    )+};
}

macro_rules! natural_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        binary_op!(nat, NatOperand, as_nat, $trait, $method, $assign, $assign_method);
        signed_rhs!($trait, $method; int, i8, i16, i32, i64, i128, isize,
            &int, &i8, &i16, &i32, &i64, &i128, &isize);
    };
}

natural_op!(Add, add, AddAssign, add_assign);
natural_op!(Mul, mul, MulAssign, mul_assign);
natural_op!(Div, div, DivAssign, div_assign);
natural_op!(Rem, rem, RemAssign, rem_assign);
natural_op!(BitAnd, bitand, BitAndAssign, bitand_assign);
natural_op!(BitOr, bitor, BitOrAssign, bitor_assign);
natural_op!(BitXor, bitxor, BitXorAssign, bitxor_assign);

impl<R: IntOperand> Sub<R> for nat {
    type Output = int;
    fn sub(self, rhs: R) -> int {
        int::from(self) - rhs
    }
}

impl<R: IntOperand> Sub<R> for &nat {
    type Output = int;
    fn sub(self, rhs: R) -> int {
        int::from(self) - rhs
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
    ($($trait:ident, $method:ident, $unsigned_result:ident);+) => {$(
        primitive_lhs!($trait, $method, nat, nat, $unsigned_result;
            u8, u16, u32, u64, u128, usize, &u8, &u16, &u32, &u64, &u128, &usize);
        primitive_lhs!($trait, $method, nat, int, int;
            i8, i16, i32, i64, i128, isize, &i8, &i16, &i32, &i64, &i128, &isize);
    )+};
}

primitive_natural_ops!(Add, add, nat; Sub, sub, int; Mul, mul, nat; Div, div, nat;
    Rem, rem, nat; BitAnd, bitand, nat; BitOr, bitor, nat; BitXor, bitxor, nat);

primitive_shifts!(nat);

impl<T: NatOperand> core::iter::Sum<T> for nat {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(nat::default(), |sum, item| sum + item)
    }
}

impl<T: NatOperand> core::iter::Product<T> for nat {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(nat::from(1u8), |product, item| product * item)
    }
}
