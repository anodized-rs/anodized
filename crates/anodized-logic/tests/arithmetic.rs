use anodized_logic::arithmetic::{int, nat};

#[test]
fn test_basics() {
    assert_eq!(int::from(1) + 1, 2);
    assert_eq!(1 + int::from(1), 2);

    let large_num = int::from(u128::MAX) + 42;
    assert_eq!(large_num - 42, u128::MAX);
}

#[test]
fn test_collatz() {
    pub fn collatz(mut n: int) -> int {
        while n > 1 {
            n = f(&n);
        }
        n
    }

    fn f(n: &int) -> int {
        if n % 2 == 0 { n / 2 } else { 3 * n + 1 }
    }

    let large_num = int::from(u128::MAX) + 42;
    assert_eq!(collatz(large_num), 1);
}

#[test]
fn exact_arithmetic_beyond_primitive_range() {
    let x = int::from(2).pow(128u32);
    assert_eq!(x, int::from(u128::MAX) + 1);
    assert_eq!(int::from(0).pow(0u32), 1);
    assert_eq!(int::from(-3).pow(3u32), -27);
    assert_eq!(int::from(-3).pow(4u32), 81);
    assert_eq!(&x * &x, x.pow(2u32));
    assert_eq!((-&x).unsigned_abs(), nat::from(2u8).pow(128u32));
    assert_eq!(
        int::from(i128::MIN).checked_div(-1),
        Some(int::from(1) << 127)
    );
    assert!(x.checked_div(0).is_none());
    assert!(x.checked_div_euclid(0).is_none());
    assert!(x.checked_rem(0).is_none());
    assert!(x.checked_rem_euclid(0).is_none());
    assert!(x.checked_next_multiple_of(0).is_none());
}

#[test]
fn signed_operations_agree_with_primitives() {
    for a in -12i32..=12 {
        let x = int::from(a);
        assert_eq!(x.signum(), a.signum());
        for b in -8i32..=8 {
            let y = int::from(b);
            assert_eq!(x.abs_diff(&y), nat::from(a.abs_diff(b)));
            assert_eq!(x.midpoint(&y), a.midpoint(b));
            assert_eq!(&x & &y, a & b);
            assert_eq!(a | &y, a | b);
            assert_eq!(&x ^ b, a ^ b);
            assert_eq!(
                x.is_multiple_of(&y),
                if b == 0 { a == 0 } else { a % b == 0 }
            );
            if b != 0 {
                assert_eq!(x.div_euclid(&y), a.div_euclid(b));
                assert_eq!(x.rem_euclid(&y), nat::from(a.rem_euclid(b).unsigned_abs()));
                assert_eq!(&x / &y, a / b);
                assert_eq!(&x % &y, a % b);
                assert_eq!(x.div_ceil(b), (f64::from(a) / f64::from(b)).ceil() as i32);
                assert_eq!(x.div_floor(b), (f64::from(a) / f64::from(b)).floor() as i32);
                assert_eq!(x.next_multiple_of(&y), x.div_ceil(&y) * &y);
            }
        }
    }
}

#[test]
fn shifts_and_assignments() {
    let mut x = int::from(-3);
    assert_eq!(!&x, -&x - 1);
    x >>= &int::from(1);
    assert_eq!(x, -2);
    x <<= 200;
    x ^= 3u8;
    x &= &int::from(3);
    x |= 4;
    x += &int::from(1);
    x *= int::from(2);
    assert_eq!(x, 16);
    assert_eq!(1u8 << int::from(200), int::from(2).pow(200u32));
    assert_eq!(int::from(-7) >> u128::MAX, -1);
    assert_eq!(x >> int::from(2).pow(128u32), 0);
}

#[test]
fn exact_shifts_beyond_machine_counts() {
    let count = nat::from(2u8).pow(256u32);
    assert_eq!(int::from(0) << &count, 0);
    assert_eq!(int::from(-17) >> &count, -1);
    assert_eq!(int::from(17) >> &count, 0);
    let mut negative = int::from(-8);
    negative >>= int::from(count);
    assert_eq!(negative, -1);
}

#[test]
#[should_panic(expected = "left shift result exceeds the supported bit length")]
fn oversized_nonzero_left_shift_panics() {
    let mut value = int::from(-1);
    value <<= nat::from(2u8).pow(256u32);
}

#[test]
#[should_panic(expected = "negative shift count")]
fn negative_shift_panics() {
    let _ = int::from(1) << -1;
}

#[test]
fn roots_logarithms_and_powers_of_two() {
    let square = nat::from(3u8).pow(200u32);
    let before_square = nat::try_from(&square - 1u8).unwrap();
    assert_eq!(square.ilog(3u8), nat::from(200u8));
    assert_eq!(int::from(3).pow(square.ilog(3u8)), square);
    assert_eq!(nat::from(1u8).checked_ilog2(), Some(nat::default()));
    assert_eq!(before_square.ilog(3u8), nat::from(199u8));
    let root = square.isqrt();
    assert_eq!(root.pow(2u32), square);
    assert_eq!(before_square.isqrt(), root - 1u8);
    assert_eq!(nat::default().isqrt(), 0);
    let power = int::from(&square).next_power_of_two();
    assert!(power.is_power_of_two());
    assert_eq!(power.next_power_of_two(), power);
    assert_eq!(int::from(power), int::from(1) << (square.ilog2() + 1u8));
    assert_eq!(int::from(-2).next_power_of_two(), nat::from(1u8));
}

#[test]
fn interop_and_inference() {
    assert_eq!(int::from(false), 0);
    assert_eq!(int::from(true), 1);
    let x = int::from(1);
    assert_eq!((&x + 2).pow(2u32), 9);
    assert_eq!(int::from_str_radix("-ff", 16).unwrap(), -255);
    assert!("1_2".parse::<int>().is_err());
    assert_eq!(format!("{:#x}", int::from(-255)), "-0xff");
    assert!(u128::try_from(&x - 2).is_err());
    assert!(u128::try_from(&x << 128).is_err());
    assert_eq!(i32::try_from(&x), Ok(1));
    let values = [int::from(2), int::from(-3)];
    assert_eq!(values.iter().sum::<int>(), -1);
    assert_eq!(values.into_iter().product::<int>(), -6);
}

#[test]
fn signed_trailing_bit_counts() {
    for n in i8::MIN..=i8::MAX {
        let x = int::from(n);
        assert_eq!(
            x.trailing_zeros(),
            (n != 0).then(|| nat::from(n.trailing_zeros()))
        );
        assert_eq!(
            x.trailing_ones(),
            (n != -1).then(|| nat::from(n.trailing_ones()))
        );
    }

    let power = int::from(-1) << 200;
    assert_eq!(power.trailing_zeros(), Some(nat::from(200u8)));
    assert_eq!((power - 1).trailing_ones(), Some(nat::from(200u8)));
}

#[test]
fn natural_bit_counts() {
    let zero = nat::from(0u8);
    assert_eq!(zero.count_ones(), zero);
    assert_eq!(zero.count_zeros(), zero);
    assert_eq!(zero.trailing_ones(), zero);
    assert_eq!(zero.trailing_zeros(), None);

    let power = nat::from(2u8).pow(200u8);
    let value = &power * 7u8;
    assert_eq!(value.count_ones(), nat::from(3u8));
    assert_eq!(value.count_zeros(), nat::from(200u8));
    assert_eq!(value.trailing_zeros(), Some(nat::from(200u8)));
    assert_eq!(value.trailing_ones(), zero);

    let ones = nat::try_from(power - 1u8).unwrap();
    assert_eq!(ones.trailing_ones(), nat::from(200u8));
    assert_eq!(ones.count_zeros(), zero);
    assert_eq!(ones.trailing_zeros(), Some(zero));
}

#[test]
fn natural_exponents() {
    use anodized_logic::arithmetic::NatOperand;

    fn check_three(exponent: impl NatOperand) {
        assert_eq!(int::from(-2).pow(&exponent), -8);
        assert_eq!(nat::from(2u8).pow(exponent), nat::from(8u8));
    }

    check_three(3u8);
    check_three(3u16);
    check_three(3u32);
    check_three(3u64);
    check_three(3u128);
    check_three(3usize);
    let three = nat::try_from(3i64).unwrap();
    check_three(&three);
    check_three(three);

    let even = nat::from(2u8).pow(128u8);
    let odd = &even + 1u8;
    assert_eq!(int::from(-1).pow(&odd), -1);
    assert_eq!(int::from(-1).pow(&even), 1);
    assert_eq!(nat::from(0u8).pow(&odd), nat::from(0u8));
    assert_eq!(nat::from(1u8).pow(&odd), nat::from(1u8));
    assert_eq!(nat::default().pow(nat::default()), nat::from(1u8));
    assert_eq!(int::from(2).pow(nat::from(16u8).ilog2()), 16);
    assert_eq!(&even - &odd, -1);
    assert_eq!(&odd * nat::from(2u8), &odd + &odd);
    assert_eq!(&even + int::from(-1), u128::MAX);
    assert_eq!(int::from(-1) >> &even, -1);
    assert_eq!(nat::try_from(int::from(&odd)).unwrap(), odd);
    assert!(nat::try_from(&int::from(-1)).is_err());
    assert!(nat::try_from(i128::MIN).is_err());
}

#[test]
fn natural_operators_and_comparisons() {
    let large = nat::from(u128::MAX) + 1u8;
    assert!(large > u128::MAX);
    assert!(-1 < nat::default());
    assert!(nat::from(1u8) != -1);
    assert_eq!(large, int::from(1) << 128);
    assert_eq!(&large / 2u8, nat::from(2u8).pow(127u8));
    assert_eq!(large.clone() % nat::from(3u8), 1);
    assert_eq!(3u8 * &large, &large * 3u8);
    assert_eq!(1u128 + large.clone(), large + 1u128);
}

#[test]
fn natural_division_and_rounding() {
    for a in 0..=12u32 {
        let x = nat::from(a);
        assert_eq!(x.is_positive(), a > 0);
        assert_eq!(x.signum(), nat::from(u32::from(a > 0)));
        assert_eq!(x.isqrt(), nat::from(a.isqrt()));
        for b in 0..=8u32 {
            let y = nat::from(b);
            assert_eq!(x.abs_diff(&y), nat::from(a.abs_diff(b)));
            assert_eq!(x.midpoint(&y), nat::from(a.midpoint(b)));
            assert_eq!(x.checked_div(&y), a.checked_div(b).map(nat::from));
            assert_eq!(x.checked_rem(&y), a.checked_rem(b).map(nat::from));
            assert_eq!(
                x.checked_div_euclid(b),
                a.checked_div_euclid(b).map(nat::from)
            );
            assert_eq!(
                x.checked_rem_euclid(b),
                a.checked_rem_euclid(b).map(nat::from)
            );
            assert_eq!(x.is_multiple_of(b), a.is_multiple_of(b));
            assert_eq!(
                x.checked_next_multiple_of(b),
                a.checked_next_multiple_of(b).map(nat::from)
            );
            if b != 0 {
                assert_eq!(x.div_euclid(b), nat::from(a / b));
                assert_eq!(x.rem_euclid(b), nat::from(a % b));
                assert_eq!(x.div_floor(b), nat::from(a / b));
                assert_eq!(x.div_ceil(b), nat::from(a.div_ceil(b)));
                assert_eq!(x.next_multiple_of(b), nat::from(a.next_multiple_of(b)));
            }
        }
    }
}

#[test]
fn natural_logs_powers_and_parsing() {
    let zero = nat::default();
    assert!(!zero.is_power_of_two());
    assert_eq!(zero.next_power_of_two(), nat::from(1u8));
    assert_eq!(zero.checked_ilog(2u8), None);
    assert_eq!(zero.checked_ilog2(), None);
    assert_eq!(zero.checked_ilog10(), None);
    let power = nat::from(2u8).pow(200u8);
    assert!(power.is_power_of_two());
    assert_eq!(power.next_power_of_two(), power);
    assert_eq!((&power + 1u8).next_power_of_two(), &power * 2u8);
    assert_eq!(power.ilog2(), nat::from(200u8));
    assert_eq!(power.pow(2u8).isqrt(), power);
    let decimal_power = nat::from(10u8).pow(100u8);
    assert_eq!(decimal_power.ilog10(), nat::from(100u8));
    assert_eq!(decimal_power.ilog(nat::from(100u8)), nat::from(50u8));
    assert_eq!(decimal_power.checked_ilog(0u8), None);
    assert_eq!(decimal_power.checked_ilog(1u8), None);
    assert_eq!(nat::from_str_radix("+ff", 16).unwrap(), nat::from(255u8));
    assert_eq!("42".parse::<nat>().unwrap(), nat::from(42u8));
    assert!("-1".parse::<nat>().is_err());
    assert!("1_0".parse::<nat>().is_err());
}

#[test]
fn natural_operator_domains() {
    let n = nat::from(21u8);
    let signed: int = &n / -4i16;
    assert_eq!(signed, -5);
    assert_eq!(-4i16 - &n, -25);
    assert_eq!(&n % int::from(-4), 1);
    assert_eq!(int::from(-4) % &n, -4);
    let negative: int = -&n;
    let complement: int = !&n;
    assert_eq!(negative, -21);
    assert_eq!(complement, -22);

    let mut bits: nat = 3u8 & &n;
    bits |= 4u16;
    bits ^= &nat::from(1u8);
    bits &= 7u32;
    assert_eq!(bits, 4);
    assert_eq!(&n & -2i8, 20);
    assert_eq!(-2i8 | &n, -1);
    bits += &n;
    bits *= 2u8;
    bits /= 3u32;
    bits %= 5usize;
    assert_eq!(bits, 1);

    let shifted: nat = 1u8 << &n;
    let signed_count: nat = 1u8 << int::from(&n);
    assert_eq!(signed_count, shifted);
    assert_eq!(shifted, nat::from(2u8).pow(&n));
    bits <<= int::from(200);
    assert_eq!(bits, nat::from(2u8).pow(200u8));
    bits >>= &n;
    assert_eq!(bits, nat::from(2u8).pow(179u8));
    let huge = &bits * &bits;
    assert_eq!(&n >> &huge, 0);
    assert_eq!(nat::default() << &huge, 0);
    assert_eq!(-2i8 >> &huge, -1);
}

#[test]
fn natural_conversions_formatting_and_folds() {
    let n = nat::from(255u8);
    assert_eq!(nat::from(false), 0);
    assert_eq!(nat::from(true), 1);
    assert_eq!(u8::try_from(&n), Ok(255));
    assert!(i8::try_from(n.clone()).is_err());
    assert!(u128::try_from(&n << 200u8).is_err());
    assert_eq!(
        format!("{n} {n:#b} {n:o} {n:x} {n:X}"),
        "255 0b11111111 377 ff FF"
    );
    let values = [nat::from(2u8), nat::from(3u8)];
    assert_eq!(values.iter().sum::<nat>(), 5);
    assert_eq!(values.into_iter().product::<nat>(), 6);
    assert_eq!(core::iter::empty::<u32>().sum::<nat>(), 0);
    assert_eq!(core::iter::empty::<nat>().product::<nat>(), 1);
}
