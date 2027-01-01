use super::shared_ops::{binary_op, primitive_lhs, shift_op};
use super::{IntOperand, NatOperand, int};

#[cfg(feature = "alloc")]
use super::shared_ops::{left_count, right_count};

use core::ops::*;

macro_rules! integer_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        binary_op!(
            int,
            IntOperand,
            as_int,
            $trait,
            $method,
            $assign,
            $assign_method
        );
    };
}

integer_op!(Add, add, AddAssign, add_assign);
integer_op!(Sub, sub, SubAssign, sub_assign);
integer_op!(Mul, mul, MulAssign, mul_assign);
integer_op!(Div, div, DivAssign, div_assign);
integer_op!(Rem, rem, RemAssign, rem_assign);
integer_op!(BitAnd, bitand, BitAndAssign, bitand_assign);
integer_op!(BitOr, bitor, BitOrAssign, bitor_assign);
integer_op!(BitXor, bitxor, BitXorAssign, bitxor_assign);

macro_rules! unary_op {
    ($trait:ident, $method:ident) => {
        impl $trait for int {
            type Output = int;
            fn $method(self) -> int {
                eval! { int(self.0.$method()) }
            }
        }

        impl $trait for &int {
            type Output = int;
            fn $method(self) -> int {
                eval! { int((&self.0).$method()) }
            }
        }
    };
}

unary_op!(Neg, neg);
unary_op!(Not, not);

// Unsigned primitive counts and their references implement both operand traits.
shift_op!(int, Shl, shl, ShlAssign, shl_assign, left_count, IntOperand);
shift_op!(
    int,
    Shr,
    shr,
    ShrAssign,
    shr_assign,
    right_count,
    IntOperand
);

macro_rules! primitive_integer_ops {
    ($($trait:ident, $method:ident);+) => {$(
        primitive_lhs!($trait, $method, int, int, int;
            i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize,
            &i8, &i16, &i32, &i64, &i128, &isize, &u8, &u16, &u32, &u64, &u128, &usize);
    )+};
}

primitive_integer_ops!(Add, add; Sub, sub; Mul, mul; Div, div; Rem, rem;
    BitAnd, bitand; BitOr, bitor; BitXor, bitxor);

impl<T: IntOperand> core::iter::Sum<T> for int {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
        eval! { iter.fold(int::from(0), |sum, item| sum + item) }
    }
}

impl<T: IntOperand> core::iter::Product<T> for int {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self {
        eval! { iter.fold(int::from(1), |product, item| product * item) }
    }
}
