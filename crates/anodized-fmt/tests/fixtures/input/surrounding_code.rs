// Some comment
use anodized::spec;

const VALUE: i32 = 42;

#[spec(requires: x > 0)]
fn foo(x: i32) -> i32 {
    x + VALUE
}

#[derive(Debug)]
struct MyStruct {
    field: i32,
}
