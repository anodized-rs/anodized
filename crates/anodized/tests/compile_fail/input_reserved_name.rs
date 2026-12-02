#![no_main]
#![allow(unused)]

use anodized::spec;

#[spec]
fn free(__anodized_input_1: u32, _: u32) {}

struct Type;

#[spec]
impl Type {
    fn associated(__anodized_value: u32) {}
}

#[spec]
trait Required {
    fn required(&self, __anodized_value: u32);
}

#[spec]
trait Provided {
    fn provided(__anodized_value: u32) {}
}

#[spec]
fn raw(r#__anodized_value: u32) {}
