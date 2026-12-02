#![no_main]
#![allow(unused)]

use anodized::spec;

struct Pair { left: u32, right: u32 }
struct Wrapper(u32);

#[spec]
fn tuple((left, right): (u32, u32)) {}

#[spec]
fn structure(Pair { left, right }: Pair) {}

#[spec]
fn wrapper(Wrapper(value): Wrapper) {}

#[spec]
fn array([left, right]: [u32; 2]) {}
