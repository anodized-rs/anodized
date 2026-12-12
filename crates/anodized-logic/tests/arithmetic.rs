use anodized_logic::arithmetic::int;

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
    assert_eq!((-&x).unsigned_abs(), x);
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
            assert_eq!(x.abs_diff(&y), a.abs_diff(b));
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
                assert_eq!(x.rem_euclid(&y), a.rem_euclid(b));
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
#[should_panic]
fn negative_shift_panics() {
    let _ = int::from(1) << -1;
}

#[test]
fn roots_logarithms_and_powers_of_two() {
    use anodized_logic::arithmetic::nat;

    let x = int::from(3).pow(200u32);
    assert_eq!(x.ilog(3), nat::from(200u8));
    assert_eq!(int::from(3).pow(x.ilog(3)), x);
    assert_eq!(int::from(1).checked_ilog2(), Some(nat::from(0u8)));
    assert_eq!((&x - 1).ilog(3), nat::from(199u8));
    assert_eq!(x.isqrt().pow(2u32), x);
    assert_eq!((&x - 1).isqrt(), x.isqrt() - 1);
    assert_eq!(int::from(0).isqrt(), 0);
    assert_eq!(int::from(-1).checked_isqrt(), None);
    assert_eq!(int::from(0).checked_ilog10(), None);
    assert_eq!(x.checked_ilog(1), None);
    assert_eq!(int::from(10).pow(20u32).ilog10(), nat::from(20u8));
    let power = x.next_power_of_two();
    assert!(power.is_power_of_two());
    assert_eq!(power.next_power_of_two(), power);
    assert_eq!(power, int::from(1) << (x.ilog2() + 1u8));
    assert_eq!(int::from(-2).next_power_of_two(), 1);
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
    use anodized_logic::arithmetic::nat;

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
    use anodized_logic::arithmetic::nat;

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
    use anodized_logic::arithmetic::{NatOperand, nat};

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
    assert_eq!(int::from(2).pow(int::from(16).ilog2()), 16);
    assert_eq!(&even - &odd, -1);
    assert_eq!(&odd * nat::from(2u8), &odd + &odd);
    assert_eq!(&even + int::from(-1), u128::MAX);
    assert_eq!(int::from(-1) >> &even, -1);
    assert_eq!(nat::try_from(int::from(&odd)).unwrap(), odd);
    assert!(nat::try_from(&int::from(-1)).is_err());
    assert!(nat::try_from(i128::MIN).is_err());
}

#[test]
fn natural_division_and_rounding() {
    use anodized_logic::arithmetic::nat;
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
    use anodized_logic::arithmetic::nat;
    let zero = nat::default();
    assert!(!zero.is_power_of_two());
    assert_eq!(zero.next_power_of_two(), nat::from(1u8));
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
    assert_eq!(decimal_power.checked_ilog(1u8), None);
    assert_eq!(nat::from_str_radix("+ff", 16).unwrap(), nat::from(255u8));
    assert_eq!("42".parse::<nat>().unwrap(), nat::from(42u8));
    assert!("-1".parse::<nat>().is_err());
    assert!("1_0".parse::<nat>().is_err());
}
