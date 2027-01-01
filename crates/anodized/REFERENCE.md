# The Anodized Reference

## `spec` Support

| Program Element                                  | `spec` Features                      |
| ------------------------------------------------ | ------------------------------------ |
| [`fn`, free or inherent `impl`](#function-specs) | Pre- and postconditions, invariants. |
| [`trait`](#trait-specs)                          | Enforces each `impl` to conform.     |
| [`for` and `while`](#loop-specs)                 | Loop invariants and variant (bound). |
| [`struct` and `enum`](#type-specs)               | Type refinements to constrain data.  |

## Cargo Features

Anodized supports `no_std`. The default `alloc` feature enables `anodized-logic/alloc`,
which provides runtime arithmetic for `int` and `nat` and `Spec` implementations for `Box` and `Vec`.

For targets without an allocator, set `default-features = false` on the `anodized` dependency.
Without `alloc`, `int` and `nat` expressions retain their abstract semantics for static analysis
but panic when evaluated at runtime.

## Build Configurations

Anodized uses `cfg` options to control how each `#[spec]` changes the Rust code.

| `--cfg` Setting                                     | Effect                   |
| --------------------------------------------------- | ------------------------ |
| [`anodized_discard_specs`](#anodized_discard_specs) | discard specs completely |
| [`anodized_embed_specs`](#anodized_embed_specs)     | embed specs for analysis |
| [`anodized_charon`](#anodized_charon)               | mark specs for Charon    |
| [`anodized_panic`](#anodized_panic)                 | runtime check: panic     |
| [`anodized_print`](#anodized_print)                 | runtime check: print     |
| [`anodized_try`](#anodized_try)                     | runtime check: `Result`  |

Select the desired options via compiler `cfg` flags, for example:

```bash
RUSTFLAGS="--cfg anodized_print" cargo test
```

### `anodized_discard_specs`

Disable embedding the specs as Rust code.

**Important:** Discarding specs removes their generated code and prevents syntax/type checking of their expressions. With no `anodized_*` flags, runtime checks are disabled, so `captures` expressions stay inert: they are type-checked but never evaluated, so a `.clone()` in a capture does not run. The separate `anodized_embed_specs` mode embeds specifications without changing the function body.

### `anodized_embed_specs`

Embed each specification as hidden Rust items alongside the annotated code, without changing the
annotated items themselves. This mode is for static-analysis tools such as Charon/Aeneas and Hax
that consume Anodized specs, so runtime instrumentation is inactive.

`anodized_embed_specs` cannot be combined with `anodized_discard_specs`, `anodized_panic`,
`anodized_print`, or `anodized_try`.

### `anodized_charon`

Enable marking embedded specifications with [Charon](https://github.com/AeneasVerif/charon) contract
attributes. Generated precondition and postcondition items are marked with
`#[charon::contract(...)]` so that Charon and Aeneas can associate them with the annotated function.

Use this setting with a nightly Rust toolchain. Like `anodized_embed_specs`, it cannot be combined
with `anodized_discard_specs` or any runtime-check setting.

`anodized_charon` selects spec embedding by itself; `anodized_embed_specs` is optional when using it.
Crates containing annotated items must register the Charon tool at the crate root:

```rust,ignore
#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]
```

## Runtime Checks

To disable runtime checks completely, run without any `anodized_*` options.

### `anodized_panic`

Checks each condition via an `assert!`, so a violation panics with a descriptive message.

### `anodized_print`

Reports each violation with `eprintln!`, so execution can continue. Useful for experiments, logging, etc.

### `anodized_try`

Enables the `try_call!` macro, which checks conditions but defers action to the caller by
returning a `Result`. See the `anodized::result` module for details.

Use `#[cfg]` attributes on individual conditions to control when checks run (see the [#[cfg] section](#cfg-configure-runtime-checks) below).

**Important:** Even when a condition's runtime check is disabled via a `#[cfg]` build setting, the compiler still validates that condition at compile time for syntax errors, unknown identifiers, type mismatches, etc.

### Fine-Grained Control

When runtime checks are enabled, use the standard `#[cfg]` attribute to select build configurations under which a condition is checked.

```rust, no_run
use anodized::spec;

#[spec(
    // Runtime checks only during `cargo test`.
    #[cfg(test)]
    requires: input > 0,

    // Runtime checks only in debug builds (like `debug_assert!`)
    #[cfg(debug_assertions)]
    ensures: |output| output.is_ok(),
)]
fn perform_complex_operation(input: i32) -> Result<i32, String> { todo!() }
```

The `#[cfg]` attribute follows standard Rust semantics: when the configuration predicate is false, the runtime check for the condition is completely omitted. This holds in every build configuration that runs checks, whether or not `anodized_print` is enabled.

**Important:** Anodized guarantees that each condition remains syntactically valid and type-correct regardless of its `#[cfg]` settings. This prevents conditions from becoming invalid between different build configurations, and keeps the entire spec always visible to analysis tools.

**Common Patterns:**

- `#[cfg(debug_assertions)]`: Check only in debug builds (like `debug_assert!`).
- `#[cfg(test)]`: Check only during testing.
- No `#[cfg]`: Always check (like `assert!`).

## Function Specs

### Preconditions, Postconditions, and Invariants

Specifications are built from conditions, which come in three flavors:

- **`requires: <conditions>`: Preconditions** must be true when the function is called.

- **`ensures: <conditions>`: Postconditions** must be true when the function returns.

- **`maintains: <conditions>`: Invariants** must hold true both before and after the function runs. It's most useful for expressing properties of `self` that a method must preserve.

You can include any number of each flavor. Conditions are combined with short-circuiting `&&`
in check order, so later conditions can depend on earlier ones being true. Entry and exit checks
form separate chains; after a condition fails, the remaining checks in that phase are skipped.

For convenience, `<conditions>` can be either a single condition or a group (i.e. `[<condition>, <condition>, ...]`).

A condition is a `bool`-valued Rust expression; as simple as that. This is a non-trivial design choice, so its benefits are explained in the section below: [Why Conditions Are Rust Expressions](#why-conditions-are-rust-expressions).

**Note** that each condition behaves as an [`Fn() -> bool`](https://doc.rust-lang.org/std/ops/trait.Fn.html)
closure, which means that it _cannot_ mutate the function's inputs, captured values (see below),
or the function's output (for a postcondition).

The conditions must be given in the following order: `requires`, `maintains`, and `ensures`. This order is enforced to mirror the logical flow of a function's execution: preconditions (`requires`) are checked upon entry, invariants (`maintains`) must hold true upon both entry and exit, and postconditions (`ensures`) are checked upon exit.

```rust, no_run
use anodized::spec;

#[spec(
    // Precondition: the vector must have room for at least one more element
    requires: vec.len() < vec.capacity() || vec.capacity() == 0,
    // Invariant: length never exceeds capacity
    maintains: vec.len() <= vec.capacity(),
)]
fn push_checked<T>(vec: &mut Vec<T>, value: T) { todo!() }
```

### `captures`: Capture Entry-Time Values

Sometimes postconditions need to compare the function's final state with its initial state. The `captures` field lets you capture values at function entry for use in postconditions.

```rust, no_run
use anodized::spec;

#[spec(
    requires: !items.is_empty(),
    captures: [
        // Copy types: captured directly
        orig_len = items.len(),
        // Non-Copy types: use .clone() explicitly
        orig_items = items.clone(),
    ],
    ensures: [
        items.len() == orig_len + 1,
        items[0] == orig_items[0],
    ],
)]
fn add_item<T: Clone + Eq>(items: &mut Vec<T>, item: T) { todo!() }

// A capture assignment may use a pattern to destructure tuples, structs, arrays, and other composite types:
#[spec(
    captures: (first, second, third) = triple,
    ensures: [
        first == triple.0,
        second == triple.1,
        third == triple.2,
    ],
)]
fn match_tuple(triple: (bool, char, i32)) { todo!() }
```

- **Capture assignments** bind a name or pattern on the left to an entry-time expression on the right, e.g. `orig_len = self.items.len()`.
- **Patterns** may be used to destructure the captured value, e.g. `Person { name, age } = person.clone()`.
- **No automatic cloning**: Each captured expression is **moved**. For a `Copy` type, a copy is made implicitly. For a non-`Copy` type, you must explicitly use `.clone()`, `.to_owned()`, or another appropriate method.
- Capturing happens **after** preconditions are checked but **before** the function body executes.
- The captured values are **only** available to postconditions, not to preconditions or the function body itself.

### Bind the Return Value in `ensures` Closures

When you write a **postcondition** (`ensures`) as a plain `bool` expression, it does not have access to the function's return value.

To give it access to the function's return value, write the condition as a closure.

```rust, no_run
use anodized::spec;

#[spec(
    ensures: |output| output > 0,
)]
fn get_positive_value() -> i32 { todo!() }
```

An output pattern can bind or destructure a return value directly, including a non-`Copy` value.
For move patterns, Anodized reconstructs the return value after each postcondition, so it can still
be returned to the caller. Use a reference pattern such as `|ref output|` when the postcondition
is naturally expressed in terms of a borrow.

Output patterns must be irrefutable. A pattern cannot mix move and `ref` bindings. A pattern that
contains `..` may bind other values only by `ref`, because the omitted values cannot be
reconstructed.

**1. Per-Group Binding**: Use the following shorthand form to set a binding for an entire group of postconditions.

```rust, no_run
use anodized::spec;

#[spec(
    // Bind the return value to `output` for the entire group of postconditions.
    ensures: |output| [
        output > input,
        output % 2 == 0,
    ],
)]
fn calculate_larger_even_result(input: i32) -> i32 { todo!() }
```

**2. Beyond Names: Destructure Return Values**

Bindings also let you destructure return values, making complex postconditions easier to read and
write. You can use irrefutable tuple, struct, slice, and nested patterns, subject to the pattern
rules above.

```rust, no_run
use anodized::spec;

#[spec(
    // Destructure the returned tuple into `(a, b)`.
    ensures: |(a, b)| [
        // Postconditions can now use the bound variables `a` and `b`.
        a <= b,
        // They can also reference the inputs.
        (a, b) == pair || (b, a) == pair,
    ],
)]
fn sort_pair(pair: (i32, i32)) -> (i32, i32) { todo!() }
```

**5. Example With All Function Spec Fields**

```rust, no_run
use anodized::spec;

#[spec(
    requires: *balance >= amount,
    maintains: *balance >= 0,
    captures: initial_balance = *balance,
    ensures: |(new_balance, receipt_amount)| [
        new_balance == initial_balance - amount,
        receipt_amount == amount,
        *balance == new_balance,
    ],
)]
fn withdraw(balance: &mut u64, amount: u64) -> (u64, u64) { todo!() }
```

### Additional Constraints

A `fn` with a `#[spec]` must conform to the following additional constraints.

#### Input Bindings

- Bind inputs to plain immutable identifiers, such as `input: T` or `items: &mut Vec<T>`.
- Input names must not start with `__anodized_`, which is reserved for internal use.
- Use immutable receiver bindings, such as `self`, `&self`, or `&mut self`. In `&mut self`, the
  reference is mutable; the binding itself is not.
- An ignored input may use `_` in any `fn` signature if its type has no `Spec!` marker.
- Give every input with a `Spec!` marker a name. Use a name such as `_input` if the implementation
  does not use it; the leading underscore avoids unused-variable warnings when instrumentation
  is disabled.

Input patterns and binding mutability are implementation details: a trait implementation can
choose different patterns from its trait declaration. Specifications should describe named whole
inputs, independently of how the body decomposes or reassigns them. Plain names also let
type-specification failures identify the input without referring to generated bindings.

Move destructuring and mutable bindings into the body:

```rust, no_run
use anodized::spec;

#[spec(
    requires: pair.0 <= u64::MAX - pair.1,
    ensures: |output| output == pair.0 + pair.1,
)]
fn sum_pair(pair: (u64, u64)) -> u64 {
    let (left, right) = pair;
    left + right
}

#[spec(
    requires: input < u64::MAX,
    ensures: |output| output == input + 1,
)]
fn increment(input: u64) -> u64 {
    let mut input = input;
    input += 1;
    input
}
```

In `increment`, the local binding copies the input, so the postcondition still sees its entry-time
value. For a non-`Copy` input, rebinding by value moves it; a postcondition that subsequently uses
the moved value produces an ordinary Rust ownership error. Use [`captures`](#captures-capture-entry-time-values)
to preserve the properties needed by the postcondition before the move. No automatic cloning is
performed. References and interior-mutable values retain their usual aliasing semantics; a copy
of a reference is not a snapshot of its referent.

For `mut self`, use a local such as `let mut this = self;` and update the body to use `this`;
Rust does not allow `let mut self = self;`.

**Drop-order caveat:** Moving a signature pattern into a body-level `let` can change destructor
order. If that order matters, rebind each whole input locally in input order, immediately
followed by its destructuring binding, including inputs that were already plain identifiers.
This retains the ordering between each input's bindings and its remaining fields. See
[Rust's drop-scope rules](https://doc.rust-lang.org/reference/destructors.html#scopes-of-function-parameters).

### Loop Specs

Anodized supports specs on loops to ensure correctness and bounded iteration.

Loop specs support the following fields:

- `maintains`: Loop invariants that must hold both before and after each iteration.
- `decreases`: A loop variant expression that shows strict progress toward termination.

**On a `for` Loop**

```rust, no_run
use anodized::spec;

#[spec(
    requires: !seq.is_empty(),
    ensures: |output| [
        seq.iter().any(|elem| *elem == output),
        seq.iter().all(|elem| *elem <= output),
    ],
)]
fn find_maximum(seq: &[u8]) -> u8 {
    let mut max = 0;

    #[spec(
        maintains: seq[0..i].iter().all(|elem| elem <= &max),
    )]
    for i in 0..seq.len() {
        if seq[i] > max {
            max = seq[i]
        }
    }

    max
}
```

**On a `while` Loop**

```rust, no_run
use anodized::spec;

#[spec(
    requires: seq.is_sorted(),
    ensures: |output| [
        output <= seq.len(),
        seq[0..output].iter().all(|item| item < value),
        seq[output..].iter().all(|item| item >= value),
    ],
)]
fn find_insert_position<T: Ord>(seq: &[T], value: &T) -> usize {
    let mut i = 0;

    #[spec(
        maintains: seq[0..i].iter().all(|item| item < value),
        decreases: seq.len() - i,
    )]
    while i < seq.len() && seq[i] < *value {
        i += 1;
    }

    i
}
```

Important restrictions:

- The **containing function** must have a `#[spec]` attribute.
- Runtime checking loop specs is **planned but not yet implemented**.

### Trait Specs

Anodized supports specs on trait methods and associated functions, which automatically constrain all implementations.

Use the following structure:

1. Put `#[spec]` on the trait.
2. Put function-level `#[spec(...)]` on trait methods or associated functions that define requirements.
3. Put `#[spec]` on each corresponding trait `impl`.
4. (Optional) Put `#[spec(...)]` on impl `fn`s to narrow the trait's spec.

```rust, no_run
use anodized::spec;

#[spec]
trait MonotonicGenerator {
    fn current(&self) -> i32;

    #[spec(
        requires: self.current() < i32::MAX,
        captures: old_val = self.current(),
        ensures: self.current() > old_val,
    )]
    fn update(&mut self);
}

struct Counter(i32);

#[spec]
impl MonotonicGenerator for Counter {
    fn current(&self) -> i32 {
        self.0
    }

    fn update(&mut self) {
        self.0 += 1;
    }
}
```

Important restrictions:

- The trait-level (or impl-level) `#[spec]` is an enabler; specification clauses belong on `fn`s, not on the trait (or impl) itself.
- Only a `fn` item may have a spec, other trait items (`const`, `type`, etc.) are not supported.
- A spec on an impl `fn` must **narrow** the spec of the trait `fn`. This is a consequence of the [Liskov substitution principle](https://en.wikipedia.org/wiki/Liskov_substitution_principle).
  - Runtime checks enforce narrowing.
  - Static analyzers **must validate** narrowing as part of verification.
- Names prefixed with `__anodized_` are internal and must not be implemented directly.

### Type Specs (a.k.a. Type Refinements)

Anodized supports type specs on `struct`s and `enum`s to constrain all their instances. This
capability is equivalent to refinement types.

**On a Struct**

```rust, no_run
use anodized::spec;

#[spec(maintains: self.a.pow(2) + self.b.pow(2) == self.c.pow(2))]
struct PythagoreanTriple {
    a: u32,
    b: u32,
    c: u32,
}

#[spec(maintains: !self.0.is_empty())]
struct NonEmptyVec<T>(Vec<T>);

#[spec(maintains: self.0.iter().rev().eq(&self.0))]
struct PalindromeVec<T: Eq>(Vec<T>);
```

**On an Enum**

```rust, no_run
use anodized::spec;

#[spec(
    maintains: match self {
        Ascending(vec) => vec.is_sorted(),
        Descending(vec) => vec.iter().rev().is_sorted(),
    }
)]
enum MonotonicVec<T: Ord> {
    Ascending(Vec<T>),
    Descending(Vec<T>),
}
```

Important restrictions:

- Runtime checks are **not implemented** yet.
- Only the `maintains` spec field is supported.

### Type Spec Enforcement

Type specs are not enforced at `#[spec]` boundaries unless a type is explicitly marked with the
`Spec!(...)` macro.

```rust, no_run
use anodized::spec;

#[spec]
struct TypeWithSpec;

#[spec]
fn update(
    input: Spec!(TypeWithSpec),
    output: Spec!(&mut TypeWithSpec, out),
) -> Spec!(TypeWithSpec) {
    todo!()
}

#[spec]
struct Container {
    enforced: Spec!(TypeWithSpec),
    unenforced: TypeWithSpec,
}
```

- `Spec!(T)`: Enforce a function input's type spec on entry, a function output's type spec on
  exit, or a field's type spec as part of its containing type's spec.
- `Spec!(T, out)`: Enforce a function input's spec only on exit (not on entry).
- `Spec!(T, inout)`: Enforce a function input's spec on both entry and exit.
- Modes `out` and `inout` are only valid for function inputs.
