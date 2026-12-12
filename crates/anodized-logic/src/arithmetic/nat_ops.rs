use super::{IntOperand, NatOperand, int, nat};
use core::ops::{Add, Mul, Sub};

// Addition and multiplication commute, including after widening to int.
macro_rules! natural_op {
    ($trait:ident, $method:ident) => {
        impl<R: NatOperand> $trait<R> for nat {
            type Output = nat;
            fn $method(self, rhs: R) -> nat {
                nat(self.0.$method(&rhs.as_nat().0))
            }
        }

        impl<R: NatOperand> $trait<R> for &nat {
            type Output = nat;
            fn $method(self, rhs: R) -> nat {
                nat((&self.0).$method(&rhs.as_nat().0))
            }
        }

        impl $trait<int> for nat {
            type Output = int;
            fn $method(self, rhs: int) -> int {
                rhs.$method(self)
            }
        }
        impl $trait<&int> for nat {
            type Output = int;
            fn $method(self, rhs: &int) -> int {
                rhs.$method(self)
            }
        }
        impl $trait<int> for &nat {
            type Output = int;
            fn $method(self, rhs: int) -> int {
                rhs.$method(self)
            }
        }
        impl $trait<&int> for &nat {
            type Output = int;
            fn $method(self, rhs: &int) -> int {
                rhs.$method(self)
            }
        }
    };
}

natural_op!(Add, add);
natural_op!(Mul, mul);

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
