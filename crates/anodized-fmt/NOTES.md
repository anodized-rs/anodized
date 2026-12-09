# Formatting Anodized Specifications

We assume that `rustfmt` was run on the source text directly before `anodized-fmt` is invoked.

Our high-level functional goal is to format the _interior_ of each Anodized `spec` attribute, and
leave the surrounding code unaltered. The formatting of Rust syntax inside a `spec`'s field values
should closely match the formatting of Rust syntax elsewhere to create a seamless UX.

We also aim to meet the following non-functional goals:

- Avoid duplicating the behaviors of `rustfmt`.
- Use existing crates to work with Rust syntax.

We choose to delegate the complex job of formatting to `rustfmt` itself. This approach is enabled by
a key aspect of Anodized's design: `spec` fields reuse the syntax of fields in a `struct` literal.
This way all complex details, such as expression layout, wrapping, and comment indentation, are
implemented by `rustfmt`.

## Formatting a File

First, lex the file with a _high-fidelity_ tokenizer for Rust, such as `ra-ap-rustc_lexer`. Then
locate the `#[spec(...)]` spans, paying attention to the fact that _all_ trivia such as comments
inside the attribute's span must be preserved. Then re-emit the file to the output, replacing each
`spec` attribute with its formatted form.

## Formatting a Spec

The goal here is to translate the `spec` attribute's tokens (including _all_ trivia) into a Rust
file for `rustfmt` to format, then translate the output back into a correctly formatted `spec`. If
any of the steps fail, detect that cleanly, and fall back to returning the original tokens.

1. **Remap the tokens.** Map `# [ spec ( FIELDS ) ]` to `& ( S { FIELDS } )`, carrying the trivia in
   every corresponding gap. This ensures that the fields will be formatted as part of a `struct`
   literal, preserving wrapping behavior in the presence of trivia. Shortening `spec` to `S` makes
   room for the three spaces in a compact `S { field }`.

2. **Mangle list-like values.** The goal here is to control the format of list-like field values.
   For readability, we want to break all non-empty list-like values into multiple lines. We also
   need to prevent a "closure list" (e.g. in `ensures: |r| [r > 0, r < 5]`) from getting wrapped in
   a block by `rustfmt`.

   - At the nesting level of fields, a list (`[...]`) follows a `:` and ends at a `,` or group end,
     ignoring trivia. This excludes slice captures followed by `=`, indexing, and brackets embedded
     in expressions. Between `:` and `[`, also allow a closure header with nonempty `|params|`,
     optionally preceded by `async`, `move`, or both in that order. No field-name table or Rust
     expression parser is needed.

   - If a list contains a non-trivia token **or a line break**, prefix its interior with exactly
     `_,\n// .\n`. This ensures that `rustfmt` will break a non-empty list onto multiple lines.

   - Split **every** recognized "closure list" (even an empty one), into two fields. Give the first
     field the value `|params| {\n// .\n}`, to format the closure's parameters. Give the second
     one the list. Both fields headers receive the same trivia as the original. Record the split's
     zero-based index among **all** recognized lists, including unsplit and empty lists.

3. **Adjust the config.** The goal here is to account for the available width due to indentation.
   Run `rustfmt --print-config current` for the source path and parse settings such as `max_width`,
   `tab_spaces`, and `hard_tabs`. Account for the base indent of the `spec` by adjusting `max_width`
   to `max_width + tab_spaces - base_indent`. Adding `tab_spaces` is necessary because `rustfmt`
   will need to indent one level inside the `fn f() {` around the payload. The `spec`'s base indent
   is the line's leading spaces and tabs even when other tokens precede the `#`. Tabs advance to
   configured tab stops in either indentation mode.

4. **Decode the output.** Re-lex the output and work on balanced token groups. The list ordinals
   are the only metadata needed from encoding. Extract the formatted tail expression and measure t
   he actual indent before its first token. Compare its bytes, including trivia, with the encoded
   expression **before** adjusting indentation. On an exact match, skip the attribute. Otherwise
   remove that measured prefix wherever it matches continuation-line whitespace.

   - At a recorded list, verify the preceding placeholder block and comma. Join the first field
     through its closure parameters to the second field's opening bracket. Remove the duplicated
     header. At each marked list start, recognize the synthetic element, comma, and `// .` comment
     across whitespace. Account for both reformatted and verbatim markers. Keep one newline before
     a formatted first item or comment, consuming the marker's own terminator when an extra newline
     survives. A genuine following `//` must survive too.

   - Invert the six-token mapping. Trim whitespace at both edges of the gap between `S` and `{`,
     preserving comments and a terminating newline for a final line comment. Remove internal brace
     padding only when the decoded fields contain no line break. Restore the base indent on
     continuation lines by editing whitespace tokens. Preserve blank lines and literal contents.
     The file already supplies the first line's indent.

## Worked Example

Input:

```rust
mod m {
    #[spec(captures:[lo,hi]=bounds, requires:[is_ready],
        // Result bounds.
        #[cfg(unix)] ensures:move |x:i32| [
        //
        x>lo,x<hi])]
    fn do_stuff(bounds: [i32; 2], is_ready: bool) -> i32 {
        todo!()
    }
}
```

Expected output:

```rust
mod m {
    #[spec(
        captures: [lo, hi] = bounds,
        requires: [
            is_ready,
        ],
        // Result bounds.
        #[cfg(unix)]
        ensures: move |x: i32| [
            //
            x > lo,
            x < hi,
        ],
    )]
    fn do_stuff(bounds: [i32; 2], is_ready: bool) -> i32 {
        todo!()
    }
}
```

### Stages

Only the lines starting with `//>` (after indentation) are annotations. The bare `//` in the source
is a real user comment. The example was verified with `rustfmt 1.8.0-stable (4a4ef493e3)`, four-
space indentation, and a file width of 100.

```rust
//> 1. Source
mod m {
    //> File-level rustfmt can leave a spec payload untouched.
    //> Formatting this field list in isolation would also lose its column budget,
    //> and a compact Rust struct literal has padding that a spec does not use.
    //> Comments after '#' or 'spec', or between ':' and a value, can also make
    //> rustfmt copy the synthetic expression verbatim. A skip must be lossless.
    #[spec(captures:[lo,hi]=bounds, requires:[is_ready],
        //> A slice on the left of '=' is a pattern. Only [is_ready] is a field list.
        //> rustfmt can keep such a short array inline.
        // Result bounds.
        //> rustfmt can wrap a multiline closure body in braces. A comment-only
        //> array can keep its old indent, and consecutive line comments can align
        //> with a preceding trailing comment. Here even the empty comment is data.
        #[cfg(unix)] ensures:move |x:i32| [
        //
        x>lo,x<hi])]
    fn do_stuff(bounds: [i32; 2], is_ready: bool) -> i32 {
        todo!()
    }
}

//> 2. Encoded input sent to rustfmt
fn f() {
//> Start at column zero. The wrapper supplies context, and the width override
//> accounts for its indent. Here the wrapper and source indents happen to match.
&(S{captures:[lo,hi]=bounds, requires:[_,
// .
is_ready],
        // Result bounds.
        #[cfg(unix)] ensures:move |x:i32| {
// .
},
        // Result bounds.
        #[cfg(unix)] ensures:[_,
// .

        //
        x>lo,x<hi]})
}

//> 3. Encoded output returned by rustfmt
fn f() {
    &(S {
        captures: [lo, hi] = bounds,
        requires: [
            _,
            //> The inserted marker comment occupies its own line.
            // .
            is_ready,
        ],
        // Result bounds.
        #[cfg(unix)]
        ensures: move |x: i32| {
            // .
        },
        // Result bounds.
        #[cfg(unix)]
        ensures: [
            _,
            // .

            //
            x > lo,
            x < hi,
        ],
    })
}

//> 4. Decoded attribute in its source context
mod m {
    //> Reverse the wrapper. Drop struct padding, keep multiline layout, and
    //> use the source indentation on continuation lines.
    #[spec(
        captures: [lo, hi] = bounds,
        //> Remove the dummy element and its comment. Keep rustfmt's comma.
        requires: [
            is_ready,
        ],
        //> List ordinal 1 was split. Keep its first header and formatted
        //> parameters once, then take the formatted array from its second field.
        // Result bounds.
        #[cfg(unix)]
        ensures: move |x: i32| [
            //> Consume the marker's extra newline and preserve the user's '//'.
            //
            x > lo,
            x < hi,
        ],
    )]
    fn do_stuff(bounds: [i32; 2], is_ready: bool) -> i32 {
        todo!()
    }
}
```

## Reading the tests

[Attribute fixtures](fixtures/attr) distinguish a required rewrite (`change`), a successful
identical result (`keep`), and `None` (`skip`). Read the harness alongside them for width, tab
settings, and base indent. It trims only the ends of each fixture and checks a second pass in its
shared formatting assertion. In particular, a comment after `spec` can yield either a skip or a
formatted attribute depending on the surrounding trivia. [Whole-file fixtures](fixtures/file) cover
discovery and byte-preserving splicing. [Integration tests](tests) also exercise delimiter errors,
indentation after a block comment, and per-file configuration.
