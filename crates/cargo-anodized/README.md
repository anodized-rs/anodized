<img width="100" alt="Anodized Logo" src="https://raw.githubusercontent.com/anodized-rs/anodized/main/assets/logo.svg">

# Cargo, Anodized

Cargo integration for [Anodized](https://github.com/anodized-rs/anodized).

## Installation

```bash
cargo install cargo-anodized
```

## Subcommands

- `fmt`: Run `rustfmt` and `anodized-fmt` on a Cargo project.
- `verify-aeneas`: Initialize an Aeneas work directory and translate a crate to Lean.

`verify-aeneas` is an early prototype: it does not generate proof obligations or
run Lean, and a successful translation does not mean the crate is verified. Run
it from the crate directory, or pass `--manifest-path path/to/Cargo.toml`.

The command creates missing configuration files in `anodized-verify-aeneas`
without overwriting existing files. Install a compatible Aeneas release bundle,
including Charon and its required Rust toolchain, in that directory's `.aeneas/`
first. The default configuration pins Aeneas `nightly-2026.11.09-5a392f4` and
Lean `v4.35.0`. Translation runs on every invocation and refuses to replace
handwritten files in the translation directory. Package selection is not yet
supported.
