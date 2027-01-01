#![cfg(not(feature = "alloc"))]

use anodized_logic::arithmetic::{int, nat};

#[test]
#[should_panic(expected = "requires the `alloc` feature")]
fn integer_conversion() {
    let _ = int::from(0);
}

#[test]
#[should_panic(expected = "requires the `alloc` feature")]
fn fallible_natural_conversion() {
    let _ = nat::try_from(-1);
}

#[test]
#[should_panic(expected = "requires the `alloc` feature")]
fn invalid_input() {
    let _ = "invalid".parse::<int>();
}

#[test]
#[should_panic(expected = "requires the `alloc` feature")]
fn empty_sum() {
    let _ = core::iter::empty::<u8>().sum::<nat>();
}
