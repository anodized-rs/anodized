<img width="100" alt="Anodized Logo" src="https://raw.githubusercontent.com/anodized-rs/anodized/main/assets/logo.svg">

# Anodized Logic

Provides helpers to embed non-trivial elements of logic into Rust code, meant to be used in
[Anodized](https://github.com/anodized-rs/anodized) specifications.

## Features

This crate supports `no_std`. The `alloc` feature is enabled by default and provides runtime
evaluation of `int` and `nat` expressions and `Spec` implementations for `Box` and `Vec`.

For targets without an allocator, set `default-features = false` on the `anodized-logic`
dependency. The arithmetic API remains available for specifications. Both `int` and `nat`
are then uninhabited, and evaluating arithmetic expressions panics.
