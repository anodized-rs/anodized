<img width="100" alt="Anodized Logo" src="https://raw.githubusercontent.com/anodized-rs/anodized/main/assets/logo.svg">

# Anodized Logic

Provides helpers to embed non-trivial elements of logic into Rust code, meant to be used in
[Anodized](https://github.com/anodized-rs/anodized) specifications.

## Features

This crate supports `no_std`. You can use `int` and `nat` in specifications for static analysis
with or without `alloc`. Expressions have the same abstract semantics in both configurations.

The `alloc` feature (enabled by default) adds support for runtime evaluation of `int` and `nat`
expressions, and provides `Spec` implementations for `Box` and `Vec`.

For targets without an allocator, set `default-features = false` on the `anodized-logic`
dependency. Without `alloc`, attempting to evaluate `int` or `nat` expressions at runtime panics.
