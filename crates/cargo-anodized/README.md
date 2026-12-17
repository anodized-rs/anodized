<img width="100" alt="Anodized Logo" src="https://raw.githubusercontent.com/anodized-rs/anodized/main/assets/logo.svg">

# Cargo, Anodized

Cargo integration for [Anodized](https://github.com/anodized-rs/anodized).

## Installation

```bash
cargo install cargo-anodized
```

## Subcommands

- `fmt`: Run `rustfmt` and `anodized-fmt` on a Cargo project.
- `run` and `test`: Run `cargo run` or `cargo test` with `--cfg anodized_panic` and
  `--cfg anodized_print` to report spec violations and panic. Pass arguments as you would to Cargo.

```bash
cargo anodized run --release -- input.txt
cargo anodized test --test integration -- --nocapture
```

These commands append to the active `RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS` environment
variable. Cargo gives those variables precedence over rustflags in Cargo configuration files.
With an explicit build target, Cargo normally applies rustflags only to target crates, so the
host-built Anodized proc macro may compile without spec checks.
