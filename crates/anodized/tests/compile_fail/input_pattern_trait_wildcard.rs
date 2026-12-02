#![no_main]
#![allow(unused)]

use anodized::spec;

#[spec]
trait Required {
    fn required(_: u32);
}

#[spec]
trait Provided {
    fn provided(_: u32) {}
}
