<img width="100" alt="Anodized Logo" src="https://raw.githubusercontent.com/anodized-rs/anodized/main/assets/logo.svg">

# Anodized-fmt

A formatter for `#[spec]` annotations in Rust code using [Anodized](https://github.com/anodized-rs/anodized).

## Overview

`anodized-fmt` reformats `#[spec]` attributes while leaving all other code unchanged. It is built on top of `anodized-core` which provides specification annotations.

## Installation

```bash
cargo install anodized-fmt
```

Or build from source:

```bash
cd crates/anodized-fmt
cargo build --release
```

## Usage

### Format Files

```bash
# Format a single file
anodized-fmt src/main.rs

# Format all Rust files in a directory
anodized-fmt src/

# Format current directory
anodized-fmt
```

### Check Mode (CI)

```bash
# Check if files are formatted without modifying them
anodized-fmt --check
```

### Configuration Options

```bash
# Print default configuration
anodized-fmt --print-config default

# Print the effective settings for a source file
anodized-fmt --print-config current src/main.rs
```

### Options

- `--check` - Check if files are formatted without modifying
- `--print-config <OPTION>` - Print configuration (default, current)
- `--verbose` / `-v` - Verbose output
- `--quiet` / `-q` - Suppress non-error output

## Configuration

For each source file, `anodized-fmt` runs `rustfmt --print-config current` with the file path.
Install `rustfmt` on your PATH and put shared settings in `rustfmt.toml` or `.rustfmt.toml`.
If you previously used `anodized-fmt.toml`, move the settings you want to keep into your rustfmt configuration.

```toml
# Use tabs for indentation when true
hard_tabs = false

# Width of an indentation level in columns
tab_spaces = 4

# Reported width for future spec line wrapping
max_width = 100
```

## Example

A single field or a list of qualifiers can stay on one line if it fits within
`max_width` including indentation. Attributes with comments or conditional
fields are not compacted.

**Before:**

```rust
#[spec(requires: x > 0, ensures: *output > 0)]
fn add_one(x: i32) -> i32 {
    x + 1
}
```

**After:**

```rust
#[spec(
    requires: x > 0,
    ensures: *output > 0,
)]
fn add_one(x: i32) -> i32 {
    x + 1
}
```

## Library Usage

```rust
use anodized_fmt::{format_file, Config};

let source = r#"
#[spec(requires: x > 0)]
fn foo(x: i32) -> i32 { x + 1 }
"#;

let config = Config::default();
let formatted = format_file(source, &config)?;
```

## How It Works

1. **Find** - Lex the source and locate outer `#[spec(...)]` attributes using balanced delimiters, including attributes inside macros
2. **Parse** - Parse each spec using `anodized-core::SpecFields` for permissive parsing
3. **Format** - Format the spec fields in source order
4. **Replace** - Replace each payload and copy the surrounding source verbatim

Individual expressions (`syn::expr::Expr`) are formatted using `prettyplease`.
