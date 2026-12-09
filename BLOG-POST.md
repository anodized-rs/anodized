# Hardening Rust With Specs

**Code and proof are cheap. The value is in the spec.**

The spec tells the agent what code to write, and what to prove about it. Anodized puts the spec in plain Rust, and in plain sight for both people and machines.

## Anodized: Specs in Plain Rust

```rust
use anodized::spec;

#[spec(
    requires: seq.is_sorted(),
    ensures: |output| match output {
        Some(index) => index < seq.len() && seq[index] == *value,
        None => seq.iter().all(|item| item != value),
    },
)]
pub fn bin_search<T: Ord>(seq: &[T], value: &T) -> Option<usize> {
    todo!()
}
```

Anodized specs are written in Rust, so there's no need for another language.

## Why Rust?

Rust is emerging as the "C of the AI age".

While there are better specialist languages in every niche, Rust is the maverick of generalist languages. It's what you'd want with you if you got shipwrecked on a deserted island... or Mars. Need to write a web service? Check. Frontend code? Check. Firmware, a compiler, or a GPU kernel? Check, check, and check.

Rust focuses on correctness and automation, and specs fit those themes well.

## Why Anodized?

Anodized meets the Rust ecosystem where it is, today.

People come to Rust for memory safety, but they stay for the tools that Just Work (TM). Systems that bring new capabilities to Rust must fit into existing workflows, instead of replacing time-tested tools and conventions. The adoption bottleneck is not a lack of capabilities but a lack of integration.

Systems such as Aeneas and Hax can already consume Anodized specs, bringing advanced validation capabilities to conventional Rust workflows.

## Batteries Included

- Anodized works with **stable Rust**.
- Get it from **crates.io:** `cargo add anodized`.
- **rustc** type-checks every spec on every build.
- **rust-analyzer** provides completion, hints, and navigation inside specs.
- Get the **Cargo plugin:** `cargo install cargo-anodized`.
- Run `cargo anodized fmt` to format both code and specs with `rustfmt`.
- Run **cargo test** with one flag to turn specs into runtime checks.
  ```bash
  RUSTFLAGS="--cfg anodized_panic" cargo test
  ```

## What's Next?

- We're making verification as easy as `cargo anodized verify`.
- We're writing [Anodized by Example](https://github.com/anodized-rs/anodized-by-example),
  showing how to use specs.
- **cargo doc**: render specs in generated documentation.
- `cargo anodized fuzz`: specs to fuzzing and PBT harnesses.
- `cargo anodized djinn`: like `rust-djinn` but with Anodized specs.

## Get Started

[GitHub](https://github.com/anodized-rs/anodized) · [Docs](https://docs.rs/anodized)
