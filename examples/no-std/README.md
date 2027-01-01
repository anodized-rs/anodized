# Anodized Example: Specs with `#![no_std]`

This example disables Anodized's default `alloc` feature in [`Cargo.toml`](Cargo.toml). Rust type
checks the `int` expression in the postcondition of [`distance`](src/lib.rs) without evaluating it.

## Building and Testing

Build the library without `std` or a global allocator.

```sh
cargo build
```

Run the unit test on the host with Anodized's `alloc` feature disabled.

```sh
cargo test --lib
```

## Property-Based Testing

The `test-spec` alias in [`.cargo/config.toml`](.cargo/config.toml) enables Anodized's `alloc`
feature and its `panic` and `try` configurations so the tests can check the specifications of
`distance` at runtime.

Run the [`proptest` test suite](src/tests/proptest.rs).

```sh
cargo test-spec proptest
```

Run the [`quickcheck` test suite](src/tests/quickcheck.rs).

```sh
cargo test-spec quickcheck
```

Run both suites and the unit test on the host.

```sh
cargo test-spec
```
