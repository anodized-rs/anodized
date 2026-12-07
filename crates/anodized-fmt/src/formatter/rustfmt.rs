use crate::{
    Config,
    lexer::{DisplayIter, Token},
};

/// Represents the most generic form of a `spec` attribute's syntax.
///
///   tokens: `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` /*4*/ FIELDS /*5*/ `)` /*6*/ `]`
pub(crate) struct SpecAttrTokens<'a, S> {
    pub hash: &'a Token<S>,
    pub trivia_1: &'a [Token<S>],
    pub left_brack: &'a Token<S>,
    pub trivia_2: &'a [Token<S>],
    pub spec: &'a Token<S>,
    pub trivia_3: &'a [Token<S>],
    pub left_paren: &'a Token<S>,
    pub trivia_4: &'a [Token<S>],
    pub fields: &'a [Token<S>],
    pub trivia_5: &'a [Token<S>],
    pub right_paren: &'a Token<S>,
    pub trivia_6: &'a [Token<S>],
    pub right_brack: &'a Token<S>,
}

pub(crate) fn format_spec_attribute(config: &Config, spec_attr: SpecAttrTokens<&str>) -> String {
    let (raw_expr, mangled_lists) = encode_payload(spec_attr);
    let fmt_input = wrap_expr(raw_expr);
    let fmt_output = run_rustfmt(config, fmt_input);
    let formatted_expr = unwrap_expr(config, &fmt_output);
    let formatted_spec = decode_payload(&formatted_expr, &mangled_lists);
    formatted_spec.iter().display_iter().to_string()
}

/// Encode a `spec` attribute's tokens as follows:
///
///   INPUT:  `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` /*4*/ FIELDS_1 /*5*/ `)` /*6*/ `]`
///   OUTPUT: `&` /*1*/ `(` /*2*/ `S`    /*3*/ `{` /*4*/ FIELDS_2 /*5*/ `}` /*6*/ `)`
///
/// Here FIELDS_1 is the input field tokens, and FIELD_2 is the list-mangled field tokens.
///
/// NOTE: `spec` maps to `S` deliberately to leave room for 3 padding spaces added near `{` and `}`.
fn encode_payload(spec_attr: SpecAttrTokens<&str>) -> (String, Vec<usize>) {
    let t1 = spec_attr.trivia_1.display_iter();
    let t2 = spec_attr.trivia_2.display_iter();
    let t3 = spec_attr.trivia_3.display_iter();
    let t4 = spec_attr.trivia_4.display_iter();
    let t5 = spec_attr.trivia_5.display_iter();
    let t6 = spec_attr.trivia_6.display_iter();
    // TODO: Handle the list-mangling later.
    let fields = spec_attr.fields.display_iter();
    let mangled_lists = vec![];
    let expr = format!("&{t1}({t2}S {t3} {{ {t4} {fields} {t5} }} {t6})");
    (expr, mangled_lists)
}

/// Wrap the expression in a `fn` to make it a valid input for a Rust parser i.e. `rustfmt`.
fn wrap_expr(input: String) -> String {
    format!("fn f() {{ {input} }}")
}

/// Tokenize the input, undo `wrap_expr`, and un-indent the remaining expression by one level.
///
/// Example:
///
/// ```rust
/// fn f() {
///     &(S {
///         // Comment
///         list: [
///             "one",
///             // Another comment
///             "two",
///         ],
///         closure: |input| input + 42,
///     })
/// }
/// ```
///
/// Should become the tokenized version of the following:
///
/// ```rust
/// &(S {
///     // Comment
///     list: [
///         "one",
///         // Another comment
///         "two",
///     ],
///     closure: |input| input + 42,
/// })
/// ```
fn unwrap_expr<'a>(config: &Config, input: &'a str) -> Vec<Token<&'a str>> {
    todo!()
}

/// A top-level group is:
/// - *not* followed by `=`, and
/// - well-formed in terms of parens, brackets, and braces.
fn find_top_level_groups<S>(tokens: &[Token<S>]) -> Vec<&[Token<S>]> {
    todo!()
}

fn run_rustfmt(config: &Config, input: String) -> String {
    // TODO: Actually run `rustfmt` on `payload_file` here later.
    //   For now, we just pretend it gives the input back unaltered.
    input
}

fn decode_payload<'a>(tokens: &[Token<&'a str>], mangled_lists: &[usize]) -> Vec<Token<&'a str>> {
    // For now, ignore `mangled_lists` and assume that list mangling did not happen.
    todo!()
}
