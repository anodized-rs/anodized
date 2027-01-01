# Anodized Example: Arithmetic without an allocator

This example uses `anodized::spec` in a `#![no_std]` library with the default `alloc`
feature disabled. Build it from this directory on the host with

```sh
cargo build
```

The [`distance` function](src/lib.rs) uses `i32::abs_diff` at runtime. Its postcondition
expresses the distance as the absolute value of a mathematical difference. For example,
`i32::MAX - i32::MIN` exceeds the range of `i32`, but the difference is well-defined
in `int` and its magnitude fits in a `u32`.

With runtime checks disabled, `#[spec]` lets Rust type-check the postcondition without
evaluating it. The arithmetic expressions retain their abstract semantics for static
analysis. Evaluating them at runtime without `alloc` would panic.

The example builds as a `staticlib` with its own panic handler and no global allocator.
The build fails if a dependency links `std` or requires an allocator.

## Property-based testing

Run both [property tests](src/tests.rs) on the host from this directory.

```sh
cargo test-spec
```

Proptest and QuickCheck each generate 10,000 pairs of `i32` values. Both use `try_call!`
to check the postcondition declared on `distance`. A postcondition failure gives the
framework a counterexample to shrink.

The [`test-spec` alias](.cargo/config.toml) enables `anodized/alloc`, `anodized_panic`,
and `anodized_try` for this test run. Ordinary `cargo build` and `cargo test --lib` keep
runtime checks and Anodized's `alloc` feature disabled.
