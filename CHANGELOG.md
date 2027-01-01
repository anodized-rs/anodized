# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Breaking Changes

- **[anodized-logic] Arithmetic API** - Use `int::from(0)` and `nat::from(0u8)` in place of
  `Default`. Parsing and fallible integer conversions now return `arithmetic::ParseError` and
  `arithmetic::OutOfRangeError`, respectively. The `IntOperand` and `NatOperand` traits are sealed,
  and their `as_int` and `as_nat` methods are now private (#276).

### Added

- **[anodized, anodized-logic] Support for `no_std`** - The default `alloc` feature enables runtime
  arithmetic and `Spec` implementations for `Box` and `Vec`. Without `alloc`, `int` and `nat` expressions
  retain their abstract semantics for static analysis but panic when evaluated at runtime (#276).
- **[anodized-logic] Underscores in integer strings** - When parsing `int` and `nat` values,
  `str::parse` and `from_str_radix` now ignore underscores after the first digit (#276).

## 0.12.0 (2026 Dec 31)

### Changed

- **[anodized-core] Streamlined `fn` checks** - With no `anodized_*` settings, the macro places
  pre/postcondition checks and capture expressions in `if false` blocks. The compiler still
  type-checks them, but they remain unevaluated even in builds without optimizations (#232, #297).
- **[anodized-core] Zero-sized inactive `captures`** - With runtime checks off, captured values
  no longer consume space in the stack frame (#301).
- **[anodized] Inlined helpers** - Helper functions called by generated code now use
  `#[inline(always)]` to reduce call overhead even in unoptimized builds (#279, #299).

## 0.11.0 (2026 Dec 18)

### Breaking Changes

- **[anodized-core] Embedded postconditions use entry-time values for `captures`** - The signature
  of the `fn __anodized_fn_ensures_*` emitted for static analysis now takes an `__anodized_inputs`
  tuple input, after the exit-time values, and immediately before `__anodized_output`. Capture
  expressions read each input's entry-time value from that tuple, including that of a method's
  receiver (#278, #287).

### Added

- **[cargo-anodized]** `cargo anodized run` and `cargo anodized test` check specs at runtime (#286,
  #288).
- **[cargo-anodized]** `cargo anodized fmt` accepts rustfmt options after `--` (#288).

## 0.10.0 (2026 Dec 13)

### Breaking Changes

- **[anodized-fmt] Formatter configuration now comes from `rustfmt`** - Install `rustfmt` on
  your `PATH` and move shared settings such as `max_width` and `tab_spaces` from
  `anodized-fmt.toml` to `rustfmt.toml` or `.rustfmt.toml`. The formatter reads settings per
  source file. The `--config`, `reorder_spec_items`, and `trailing_comma` options were removed.
  Library callers can use `Config::for_file` to load the settings for a path and import
  `format_file` and `check_file` from the crate root (#265, #270).

### Added

- **[anodized-logic] Arbitrary-precision natural numbers and expanded integer arithmetic** -
  Use `nat` for nonnegative values in specifications. Both `nat` and `int` support bitwise
  operations, shifts, checked division, and comparisons with primitive integers. Subtracting
  two `nat` values yields an `int` so the difference can be negative (#280).

### Changed

- **[anodized-fmt] Spec attributes use rustfmt layout** - The formatter finds `#[spec(...)]`
  inside macros, preserves field order, and delegates expression layout to `rustfmt`. Short
  specs can fit on one line, while nonempty condition lists span multiple lines (#261, #265,
  #268, #270).

### Fixed

- **[anodized-fmt] Comment markers in literals** - Specs containing strings such as
  `"https://example.org"` now format correctly (#269).
- **[anodized-fmt] Check-mode exit status** - `--check` succeeds on correctly formatted files
  and reports failure for files that need formatting, including in quiet mode (#265).

## 0.9.0 (2026 Dec 06)

### Breaking Changes

- **[anodized-core] Restricted input patterns on specified functions** - Bind each input to a
  plain immutable identifier or use `_` to ignore it. Inputs with a `Spec!` marker require a
  name, and the `__anodized_` prefix is reserved. Move destructuring and mutable bindings into
  the function body (#251).

### Changed

- **[anodized-core] Multi-clause checks now short-circuit** - Entry and exit checks each stop
  at the first false condition, so an earlier clause can guard a later one (#248).
- **[cargo-anodized] Reorganized subcommands** - Each command now lives in a self-contained
  module (#245).

### Fixed

- **[cargo-anodized] Cargo plugin invocation** - Subcommands such as `cargo anodized fmt` now
  work through Cargo, and their usage text shows the `cargo anodized` prefix (#256, #257).

## 0.8.0 (2026 Oct 29)

### Breaking Changes

- **[anodized-core] Explicit analysis modes and spec encodings** - Renamed `Mode::ChangeNothing`,
  `Mode::EmbedSpecs`, and `Mode::InjectChecks` to `Mode::Off`, `Mode::Static`, and `Mode::Dynamic`.
  Replaced the `SpecEmbedding` struct and its `uses_charon` flag with the `SpecEncoding` enum,
  whose variants are `Default`, `Charon`, and `Hax` (#236, #128).

### Added

- **[anodized] Hax integration** - `--cfg anodized_hax` translates specifications into
  `hax_lib` annotations for static verification, including function contracts, loop invariants,
  and loop decreases clauses (#128).
  For more information on Hax, see: https://github.com/pereq-dev/hax.
- **[anodized-logic] Logical values for static analysis** - `Logical<T>` and allows using `==` and
  duplicating values in specifications without requiring `T: Eq` or `T: Copy`.
  Logical equality cannot be evaluated at runtime (#242).
- **[cargo-anodized] Optional Z3 wrapper** - Enable the `z3` feature to use
  `cargo anodized z3-smt2-in`, which emulates `z3 -smt2 -in` (#228, #229).

### Changed

- **[workspace] Lowered the minimum supported Rust version to 1.93** (#238).

## 0.7.0 (2026 Sep 27)

### Breaking Changes

- **[anodized-core] Revised the public specification AST** - `Spec` is now `FnSpec`, `DataSpec`
  is now `TypeSpec`, and postcondition patterns are represented by `TamePat`. Parsing is now
  contextual through `Specified`, replacing direct parsing of a standalone function spec (#207,
  #209, #219).
- **[anodized] Simplified `try_call!` failure values** - `anodized::result::Error::{Pre, Post}`
  no longer carry a formatted diagnostic-message payload; `Post` retains the function output
  (#186).

### Added

- **[anodized] Opt-in, enforceable type refinements with `Spec!(...)`** - Mark function inputs,
  outputs, and fields to enforce their type specifications at their relevant boundaries.
  Input markers support the `out` and `inout` modes, and refinements compose recursively through
  references, slices, arrays, `Option`, `Result`, `Box`, `Vec`, and tuples (#191, #217, #219).
- **[anodized] More expressive postcondition output patterns** - `ensures:` bindings can now use
  irrefutable destructuring and move patterns, while preserving the value returned to the caller
  (#196, #199, #205).
- **[anodized-core] Trait methods support input patterns** - Trait function specifications now
  handle supported argument patterns when forwarding calls to their implementation shims (#162).
- **[cargo-anodized] `cargo anodized fmt`** - Added a Cargo plugin that runs `rustfmt` and
  `anodized-fmt`, with package, manifest, workspace, check, and verbose options (#215).
- **[anodized-core] Charon/Aeneas spec embedding** - `--cfg anodized_embed_specs` emits embedded
  specification items, and `--cfg anodized_charon` additionally marks supported preconditions
  and postconditions with Charon contract attributes (#212).

### Fixed

- **[anodized-core] `#[cfg]` on a condition is honored in every check mode** - The guard was
  emitted only alongside the printing path, so a condition gated off by its `#[cfg]` was still
  checked under `--cfg anodized_panic` without `--cfg anodized_print` (#192).
- **[anodized-core] Robust pattern handling in postconditions** - Fixed edge cases involving
  wildcards, `mut`, `@`, type ascriptions, references, and boxed values, with clearer compiler
  diagnostics for unsupported patterns (#199, #205).
- **[anodized-core] Function bodies and captures use the appropriate closure traits** - Bodies
  that require `FnOnce` compile correctly, while capture expressions remain mutation-free (#187,
  #202).

### Changed

- **[anodized-core] Invalid `anodized_*` configuration combinations now fail early** -
  `anodized_try` requires `anodized_panic`; spec embedding and discarding cannot be combined with
  runtime-check settings (#214).
- **[anodized-core] Runtime-check diagnostics again identify pre- and post-invariant failures**
  (#197).

## 0.6.0 (2026 Aug 08)

### Breaking Changes

- **[anodized] Revised function-spec syntax** - `captures:` now uses assignments (`pattern = expression`) instead of `expression as pattern`; the automatic `old_` capture binding is removed. Postcondition output bindings now belong to each `ensures:` clause, for example `ensures: |result| [condition_a, condition_b]`; `binds:` and `inspects:` are no longer supported (#173, #178, #179, #180).
- **[anodized] Tightened condition evaluation** - Preconditions and invariants are no longer written as closures, and condition evaluation must implement `Fn`, preventing mutations of captured state (#157, #163).
- **[workspace] Raised the minimum supported Rust version to 1.95** (#158).
- **[anodized-core] Reworked the public specification AST** - `PreCondition` is now `Condition`, postconditions store an optional pattern and expression, and parser terminology/types now use fields (`SpecFields` and `syn::FieldValue`) instead of arguments (`SpecArgs` and `SpecArg`) (#165, #178, #181).

### Added

- **[anodized] `try_call!` and `anodized::result`** - With `--cfg anodized_try` and `--cfg anodized_panic`, wrap a specified call to receive a `Result` that distinguishes precondition and postcondition failures. This enables fuzzing and property-based testing to discard invalid inputs without masking postcondition failures (#156, #158, #159, #160).
- **[examples] Property-based and fuzzing examples for binary search** - Added QuickCheck, proptest, and cargo-fuzz demonstrations using `try_call!` (#166, #167).
- **[anodized] Postcondition closure-array form** - A single output pattern can bind the return value for a group of postconditions, e.g. `ensures: |output| [first_check, second_check]` (#179).
- **[anodized-fmt] Array formatting and comment preservation in arrays** (#140).

### Changed

- **[anodized-core] Improved runtime-check instrumentation and spec embedding** - Checks now enforce `bool` results and use mode-specific configuration internally (#143, #151, #153, #154).
- **[workspace] Expanded CI coverage** - Added checks for test utilities and fuzz targets, including formatter fuzzing (#141, #142).

### Documentation

- **[anodized] Refined the README introduction and positioning** (#155).

## 0.5.1 (2026 May 29)

### Fixed

- **[anodized] Removed a prototyping leftover from trait narrowing build-fail tests**.

### Changed

- **[anodized] Test suite cleanup for Clippy compliance** - Updated test code patterns and lint allowances in test files (#136).
- **[workspace] Updated repository URLs after ownership transfer** - Crate metadata, README links/badges, and diagnostics issue links now point to `anodized-rs/anodized` (#138).

### Documentation

- **[anodized] README refinements** - Clarified project positioning, ecosystem fit, and relationship to existing efforts (#137).

## 0.5.0 (2026 May 28)

### Breaking Changes

- **[anodized] Runtime mode selection moved from Cargo features to compiler `cfg` flags** - Removed `runtime-check-and-panic`, `runtime-check-and-print`, and `runtime-no-check` features; use flags such as `--cfg anodized_panic` or `--cfg anodized_print` instead (#118).
- **[anodized-core] `Backend` became `Config`** - Instrumentation configuration APIs were renamed and cleaned up (#131).

### Added

- **[anodized-logic] Quantifiers `exists` and `forall`** (#115).
- **[anodized] Data specs on `struct` and `enum`** - `#[spec]` now supports data-level invariants on these items (#121).
- **[anodized] Loop specs on `for` and `while`** - Added loop invariant (`maintains`) and loop variant (`decreases`) support (#122).
- **[anodized-core] Trait spec narrowing** - `impl` trait methods can narrow trait-level specs, with checks in place (#124).
- **[anodized-logic] `int` type for embedding integer arithmetic in specs** (#127).
- **[anodized-logic] Material implication and opaque expressions** (#129).
- **[anodized] `cfg(anodized_discard_specs)`** - Allows dropping spec embedding while still compiling normal code (#130).
- **[anodized-core] `fn` qualifiers in spec annotations** (#133).

### Changed

- **[workspace] Introduced the `anodized-macros` crate** - Macro implementation moved out of the `anodized` crate and re-exported from there (#126).
- **[anodized-core] Embedded spec elements now use internal `fn __anodized_*` items** (#120).
- **[anodized-core] `instrument_fn` was generalized to work with function items across contexts** (`ItemFn`, `TraitItemFn`, `ImplItemFn`) (#119).

### Documentation

- **[anodized] README updates for loop specs and related guidance** (#122).
- **[anodized] Split docs into `README` and `REFERENCE`** for clearer user guidance and API details (#134).

## 0.4.0 (2026 Apr 19)

### Breaking Changes

- **[anodized-core] `Condition` became `PreCondition`** - Preconditions are now represented as zero-argument closures.
- **[anodized-core] `Capture.alias` became `Capture.pat`** - Captures now bind with full Rust patterns, not only identifiers. A pattern must still be irrefutable.
- **[anodized-core] `Spec` internals changed** - `Spec` now tracks source span and exposes helper methods such as `is_empty` and `spec_err`.

### Added

- **[anodized] Trait specs support** - `#[spec]` on traits and trait `impl` blocks, with compile-fail checks for unsupported placements (#71).
- **[anodized-core] Patterns in `captures`** - Destructuring in captures is now supported, e.g. `captures: expr as (a, b)` (#100).
- **[anodized-fmt] Experimental: New formatter package** - Added a dedicated formatter (CLI and library) for `#[spec]` attributes, including `--check` mode and TOML config support (#92).
- **[anodized-core] `SpecArgs` for permissive parsing** - Added a raw spec representation that can hold partially-valid specs for tooling workflows (#94).

### Fixed

- **[anodized] Preconditions no longer permit early function exit** - Preconditions are wrapped in closures to prevent `return` from escaping the instrumented function (#69).
- **[anodized] Captures no longer permit early function exit** - Each capture expression is evaluated in a closure to prevent `return` from escaping the instrumented function (#107).
- **[anodized-core] Improved `captures` diagnostics and parsing behavior** - Simplified parsing and clearer errors for invalid capture forms (#101).
- **[anodized-fmt] Preserve comments in formatted specs** - Comments inside `#[spec]` attributes are now preserved (with documented skip cases) (#106).

### Changed

- **[workspace] CI now checks formatting and lints** (#105).
- **[workspace] Minor maintenance and Clippy cleanups** (#99).
- **[workspace] VS Code rust-analyzer settings updates** - Added setup for selecting spec runtime behavior (#68, #95).

### Documentation

- **[anodized] Documented trait specs feature in README** (#104).
- **[anodized] Quickstart and Cargo feature docs updates** (#89, #91).
- **[workspace] Added crates.io typo redirect package/docs** (#67).

## 0.3.0 (2025 Dec 11)

### Breaking Changes

- **Fixed handling `return` statements in a `fn` body** - Returns no longer bypass runtime checks.
- **Must explicitly select a `runtime-*` behavior** - See below.

### Added

- Support for capturing entry-time values via `captures:`.
- Explicit `runtime-*` behavior settings: `check-and-panic`, `check-and-print`, `no-check`.

## 0.2.1 (2025 Aug 26)

### Breaking Changes

- **Renamed `#[contract]` to `#[spec]`** - The main attribute macro has been renamed from `contract` to `spec` to avoid confusion with blockchain smart contracts and improve discoverability (#23)
- **Renamed `Contract` type to `Spec`** - The exposed data type follows the same renaming for consistency

### Added

- Support for `#[cfg(...)]` attributes on individual conditions, allowing conditional compilation of runtime checks (#14)
- Support for array syntax in conditions - multiple conditions can now be specified as arrays: `requires: [cond1, cond2]` (#9)
- Improved error messages for misplaced macro attributes (#19)

### Changed

- Enforced parameter order in the `#[spec]` macro - conditions must now appear in the order: `requires`, `maintains`, `ensures` (#12)
- Improved internal parsing architecture (#15)
- Enhanced test coverage with unit tests for instrumentation (#18)

### Documentation

- Completely revised README with clearer examples and motivation (#21)
- Added project logo (#20)
- Clarified dual MIT/Apache-2.0 licensing (#13)

## 0.1.0 (2025 Aug 20)

Initial release
