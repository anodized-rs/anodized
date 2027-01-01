#[cfg(feature = "alloc")]
use super::nat;

#[cfg(feature = "alloc")]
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
                eval! { $ty(self.0.$method(&rhs.$borrow().0)) }
            }
        }

        impl<R: $operand> $trait<R> for &$ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                eval! { $ty((&self.0).$method(&rhs.$borrow().0)) }
            }
        }

        impl<R: $operand> $assign<R> for $ty {
            fn $assign_method(&mut self, rhs: R) {
                eval! { self.0.$assign_method(&rhs.$borrow().0) }
            }
        }
    };
}

// Accept an unbounded count at the API boundary; the backend shifts by primitives.
#[cfg(feature = "alloc")]
pub(super) fn left_count(bits: u64, count: &nat) -> u128 {
    if bits == 0 {
        return 0;
    }
    count
        .0
        .to_u128()
        .expect("left shift result exceeds the supported bit length")
}

#[cfg(feature = "alloc")]
pub(super) fn right_count(bits: u64, count: &nat) -> u64 {
    // Once all magnitude bits have shifted out, floor division gives
    // zero for nonnegative values and minus one for negative values.
    count.0.to_u64().map_or(bits, |n| n.min(bits))
}

macro_rules! shift_op {
    ($ty:ident, $trait:ident, $method:ident, $assign:ident, $assign_method:ident, $count:ident $(, $bound:ident)?) => {
        impl<R: NatOperand $(+ $bound)?> $trait<R> for $ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                eval! {
                    let count = $count(self.0.bits(), &rhs.as_nat());
                    $ty(self.0.$method(count))
                }
            }
        }

        impl<R: NatOperand $(+ $bound)?> $trait<R> for &$ty {
            type Output = $ty;
            fn $method(self, rhs: R) -> $ty {
                eval! {
                    let count = $count(self.0.bits(), &rhs.as_nat());
                    $ty((&self.0).$method(count))
                }
            }
        }

        impl<R: NatOperand $(+ $bound)?> $assign<R> for $ty {
            fn $assign_method(&mut self, rhs: R) {
                eval! {
                    let count = $count(self.0.bits(), &rhs.as_nat());
                    self.0.$assign_method(count)
                }
            }
        }
    };
}

pub(super) use {binary_op, primitive_lhs, shift_op};
