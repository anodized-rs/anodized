#![no_main]
#![allow(unused)]

use anodized::{spec, types::Spec};

#[spec]
trait Required<T: Spec> {
    fn required(_: u32, _: Spec!(T), _: u32);
}

#[spec]
trait Provided<T: Spec> {
    fn provided(_: u32, _: Spec!(T), _: u32) {}
}
