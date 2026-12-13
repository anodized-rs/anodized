use super::int;
use num_traits::ToPrimitive;

// Promote a primitive left operand before applying an operator to an unbounded right operand.
macro_rules! primitive_lhs {
    ($trait:ident, $method:ident, $rhs:ident, $promote:ident, $result:ident; $($lhs:ty),+) => {$(
        impl $trait<$rhs> for $lhs {
            type Output = $result;
            fn $method(self, rhs: $rhs) -> $result { $promote::from(self).$method(rhs) }
        }

        impl $trait<&$rhs> for $lhs {
            type Output = $result;
            fn $method(self, rhs: &$rhs) -> $result { $promote::from(self).$method(rhs) }
        }
    )+};
}

macro_rules! binary_op {
    ($ty:ident, $operand:ident, $borrow:ident, $trait:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        impl<R: $operand> $trait<R> for $ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                $ty(self.0.$method(&rhs.$borrow().0))
            }
        }

        impl<R: $operand> $trait<R> for &$ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                $ty((&self.0).$method(&rhs.$borrow().0))
            }
        }

        impl<R: $operand> $assign<R> for $ty {
            fn $assign_method(&mut self, rhs: R) {
                self.0.$assign_method(&rhs.$borrow().0)
            }
        }
    };
}

// Accept an unbounded count at the API boundary; the backend shifts by primitives.
pub(super) fn left_count(bits: u64, count: &int) -> u128 {
    assert!(!count.is_negative(), "negative shift count");
    if bits == 0 {
        return 0;
    }
    count
        .0
        .to_u128()
        .expect("left shift result exceeds the supported bit length")
}

pub(super) fn right_count(bits: u64, count: &int) -> u64 {
    assert!(!count.is_negative(), "negative shift count");
    // Once all magnitude bits have shifted out, floor division gives
    // zero for nonnegative values and minus one for negative values.
    count.0.to_u64().map_or(bits, |n| n.min(bits))
}

macro_rules! shift_op {
    ($ty:ident, $trait:ident, $method:ident, $assign:ident, $assign_method:ident, $count:ident) => {
        impl<R: IntOperand> $trait<R> for $ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                let count = $count(self.0.bits(), &rhs.as_int());
                $ty(self.0.$method(count))
            }
        }

        impl<R: IntOperand> $trait<R> for &$ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                let count = $count(self.0.bits(), &rhs.as_int());
                $ty((&self.0).$method(count))
            }
        }

        impl<R: IntOperand> $assign<R> for $ty {
            fn $assign_method(&mut self, rhs: R) {
                let count = $count(self.0.bits(), &rhs.as_int());
                self.0.$assign_method(count)
            }
        }
    };
}

// A primitive base widens according to its own sign domain for either count type.
macro_rules! primitive_shifts {
    ($rhs:ident) => {
        primitive_shifts!($rhs, Shl, shl);
        primitive_shifts!($rhs, Shr, shr);
    };
    ($rhs:ident, $trait:ident, $method:ident) => {
        primitive_lhs!($trait, $method, $rhs, nat, nat;
            u8, u16, u32, u64, u128, usize, &u8, &u16, &u32, &u64, &u128, &usize);
        primitive_lhs!($trait, $method, $rhs, int, int;
            i8, i16, i32, i64, i128, isize, &i8, &i16, &i32, &i64, &i128, &isize);
    };
}

pub(super) use {binary_op, primitive_lhs, primitive_shifts, shift_op};
