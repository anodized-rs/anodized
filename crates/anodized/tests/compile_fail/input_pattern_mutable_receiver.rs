#![no_main]
#![allow(unused)]

use anodized::spec;

struct Value;

#[spec]
impl Value {
    fn f(mut self) {}
}
