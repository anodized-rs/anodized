#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]
#![allow(unused)]

use anodized::spec;

#[spec]
trait Trait<T: Ord> {
    #[spec(requires: lower < upper)]
    fn func_1(lower: i32, upper: i32) {
        unimplemented!()
    }

    #[spec(requires: bounds.lower < bounds.upper)]
    fn func_2(bounds: &Bounds<T>) {
        unimplemented!()
    }

    #[spec(
        requires: bounds.lower < bounds.upper,
        ensures: |output| [
            output >= bounds.lower,
            output < bounds.upper,
        ],
    )]
    fn func_3(input: T, bounds: &Bounds<T>) -> T {
        unimplemented!()
    }
}

struct Bounds<T> {
    lower: T,
    upper: T,
}

struct Type<T> {
    _phantom: std::marker::PhantomData<T>,
}

#[spec]
impl<T: Ord> Trait<T> for Type<T> {
    fn func_1(_: i32, _: i32) {}
    fn func_2(_: &Bounds<T>) {}
    fn func_3(i: T, _: &Bounds<T>) -> T {
        i
    }
}

#[cfg(all(anodized_print, anodized_panic))]
#[test]
#[should_panic(expected = "precondition failed")]
fn test_1() {
    let _ = Type::<i32>::func_1(42, 1);
}

#[cfg(all(anodized_print, anodized_panic))]
#[test]
#[should_panic(expected = "precondition failed")]
fn test_2() {
    let _ = Type::func_2(&Bounds {
        lower: 42,
        upper: 1,
    });
}

#[cfg(all(anodized_print, anodized_panic))]
#[test]
#[should_panic(expected = "postcondition failed")]
fn test_3() {
    let _ = Type::func_3(42, &Bounds { lower: 1, upper: 5 });
}
