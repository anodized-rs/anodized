//! Module for the internal use of `anodized_macros`.

use core::marker::PhantomData;

use crate::types::Spec;

/// Apply the closure to an owned value and then recover it.
#[inline(always)]
pub fn apply_keep<T, U>(closure: impl Fn(U) -> (T, U), value: U) -> (T, U) {
    closure(value)
}

/// Carry the capture tuple's type without storing it or inheriting its auto traits.
#[inline(always)]
pub fn capture_phantom<T>(_: T) -> PhantomData<fn() -> T> {
    PhantomData
}

/// Type-check capture patterns in the unreachable postcondition block.
#[inline(always)]
pub fn unpack_phantom<T>(_: PhantomData<fn() -> T>) -> T {
    unreachable!()
}

/// Coerce the closure's input to a type based on a reference.
#[inline(always)]
pub fn coerce_input<T>(_: impl Fn(T), _: &T) {}

/// Make the evaluated closure mutation-free by coercing it to `Fn`.
#[inline(always)]
pub fn eval<T>(closure: impl Fn() -> T) -> T {
    closure()
}

/// Coerce the evaluated closure to `FnOnce`.
///
/// For details, see: <https://github.com/anodized-rs/anodized/issues/201>
#[inline(always)]
pub fn eval_once<T>(closure: impl FnOnce() -> T) -> T {
    closure()
}

/// Evaluate a type spec on a type that implements the `Spec` trait.
#[inline(always)]
pub fn eval_type_spec<T: Spec + ?Sized>(value: &T) -> bool {
    value.predicate()
}
