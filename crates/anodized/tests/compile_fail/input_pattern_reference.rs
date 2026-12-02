#![no_main]
#![allow(unused)]

use anodized::spec;

#[spec]
fn f(&(left, right): &(u32, u32)) {}
