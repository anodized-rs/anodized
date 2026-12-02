#![no_main]
#![allow(unused)]

use anodized::spec;

#[spec]
fn f(ref value: u32) {}
