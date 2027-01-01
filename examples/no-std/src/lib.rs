#![no_std]

use anodized::arithmetic::int;
use anodized::spec;

/// Returns the distance between two signed integers.
#[spec(ensures: |output| output == (int::from(x) - y).unsigned_abs())]
pub fn distance(x: i32, y: i32) -> u32 {
    x.abs_diff(y)
}

#[test]
fn full_range_distance() {
    assert_eq!(distance(i32::MAX, i32::MIN), u32::MAX);
}

#[cfg(all(test, anodized_try))]
mod tests {
    mod proptest;
    mod quickcheck;
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
