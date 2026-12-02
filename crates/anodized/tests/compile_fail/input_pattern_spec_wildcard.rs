#![no_main]
#![allow(unused)]

use anodized::{spec, types::Spec};

#[spec]
fn on_entry<T: Spec>(_: u32, _: Spec!(T), _: u32) {}

#[spec]
fn on_exit<T: Spec>(_: u32, _: Spec!(&mut T, out), _: u32) {}

#[spec]
fn on_entry_and_exit<T: Spec>(_: u32, _: Spec!(&mut T, inout), _: u32) {}
