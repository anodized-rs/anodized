use super::{IntOperand, int, nat};
use core::ops::*;
use num_traits::ToPrimitive;

macro_rules! reverse_op {
    ($trait:ident, $method:ident) => {
        reverse_op!(@types
            $trait, $method, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, &i8,
            &i16, &i32, &i64, &i128, &isize, &u8, &u16, &u32, &u64, &u128, &usize
        );
    };
    (@types $trait:ident, $method:ident, $($ty:ty),+) => {$(
        impl $trait<int> for $ty {
            type Output = int;
            fn $method(self, rhs: int) -> int { int::from(self).$method(rhs) }
        }

        impl $trait<&int> for $ty {
            type Output = int;
            fn $method(self, rhs: &int) -> int { int::from(self).$method(rhs) }
        }
    )+}
}

macro_rules! binary_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        reverse_op!($trait, $method);

        impl<R: IntOperand> $trait<R> for int {
            type Output = int;
            fn $method(self, rhs: R) -> int {
                int(self.0.$method(&rhs.as_int().0))
            }
        }

        impl<R: IntOperand> $trait<R> for &int {
            type Output = int;
            fn $method(self, rhs: R) -> int {
                int((&self.0).$method(&rhs.as_int().0))
            }
        }

        impl<R: IntOperand> $assign<R> for int {
            fn $assign_method(&mut self, rhs: R) {
                self.0.$assign_method(&rhs.as_int().0)
            }
        }
    };
}

binary_op!(Add, add, AddAssign, add_assign);
binary_op!(Sub, sub, SubAssign, sub_assign);
binary_op!(Mul, mul, MulAssign, mul_assign);
binary_op!(Div, div, DivAssign, div_assign);
binary_op!(Rem, rem, RemAssign, rem_assign);
binary_op!(BitAnd, bitand, BitAndAssign, bitand_assign);
binary_op!(BitOr, bitor, BitOrAssign, bitor_assign);
binary_op!(BitXor, bitxor, BitXorAssign, bitxor_assign);

macro_rules! unary_op {
    ($trait:ident, $method:ident) => {
        impl $trait for int {
            type Output = int;
            fn $method(self) -> int {
                int(self.0.$method())
            }
        }

        impl $trait for &int {
            type Output = int;
            fn $method(self) -> int {
                int((&self.0).$method())
            }
        }
    };
}

unary_op!(Neg, neg);
unary_op!(Not, not);

trait ShiftCount {
    fn shift_count(self) -> u128;
}

macro_rules! primitive_counts {
    ($($ty:ty),+) => {$(
        impl ShiftCount for $ty {
            fn shift_count(self) -> u128 { u128::try_from(self).expect("negative shift count") }
        }

        impl ShiftCount for &$ty {
            fn shift_count(self) -> u128 { (*self).shift_count() }
        }
    )+}
}

primitive_counts!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl ShiftCount for &int {
    fn shift_count(self) -> u128 {
        assert!(!self.is_negative(), "negative shift count");
        // Larger counts already discard every bit on a right shift or exceed
        // addressable memory on a nonzero left shift.
        self.0.to_u128().unwrap_or(u128::MAX)
    }
}

impl ShiftCount for int {
    fn shift_count(self) -> u128 {
        (&self).shift_count()
    }
}

impl ShiftCount for &nat {
    fn shift_count(self) -> u128 {
        self.0.to_u128().unwrap_or(u128::MAX)
    }
}

impl ShiftCount for nat {
    fn shift_count(self) -> u128 {
        (&self).shift_count()
    }
}

macro_rules! shift_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        reverse_op!($trait, $method);

        impl<R: ShiftCount> $trait<R> for int {
            type Output = int;
            fn $method(self, rhs: R) -> int {
                int(self.0.$method(rhs.shift_count()))
            }
        }

        impl<R: ShiftCount> $trait<R> for &int {
            type Output = int;
            fn $method(self, rhs: R) -> int {
                int((&self.0).$method(rhs.shift_count()))
            }
        }

        impl<R: ShiftCount> $assign<R> for int {
            fn $assign_method(&mut self, rhs: R) {
                self.0.$assign_method(rhs.shift_count())
            }
        }
    };
}

shift_op!(Shl, shl, ShlAssign, shl_assign);
shift_op!(Shr, shr, ShrAssign, shr_assign);

impl<T: IntOperand> core::iter::Sum<T> for int {
    fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(int::from(0), |sum, item| sum + item)
    }
}

impl<T: IntOperand> core::iter::Product<T> for int {
    fn product<I: Iterator<Item = T>>(iter: I) -> Self {
        iter.fold(int::from(1), |product, item| product * item)
    }
}
