#![no_main]
#![allow(unused)]

use anodized::{spec, types::Spec};

#[spec]
fn on_entry<T: Spec>(_: Spec!(T)) {}

#[spec]
fn on_exit<T: Spec>(_: Spec!(&mut T, out)) {}

#[spec]
fn on_entry_and_exit<T: Spec>(_: Spec!(&mut T, inout)) {}
