use ra_ap_rustc_lexer::TokenKind;

use crate::{
    Config,
    lexer::{DisplayIter, Token, tokenize_file},
};

#[cfg(test)]
mod tests;

/// Represents the most generic form of a `spec` attribute's syntax.
///
///   tokens: `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS `)` /*4*/ `]`
pub(crate) struct SpecAttrTokens<'a, S> {
    pub hash: Token<S>,
    pub trivia_1: &'a [Token<S>],
    pub left_brack: Token<S>,
    pub trivia_2: &'a [Token<S>],
    pub spec: Token<S>,
    pub trivia_3: &'a [Token<S>],
    pub left_paren: Token<S>,
    /// All tokens inside the payload delimiters, including leading and trailing trivia.
    pub fields: &'a [Token<S>],
    pub right_paren: Token<S>,
    pub trivia_4: &'a [Token<S>],
    pub right_brack: Token<S>,
}

pub(crate) struct SpecAttrTokenMapping<S> {
    pub hash: TokenKind,
    pub left_brack: TokenKind,
    pub spec_ident: S,
    pub left_paren: TokenKind,
    pub right_paren: TokenKind,
    pub right_brack: TokenKind,
}

impl SpecAttrTokenMapping<&'static str> {
    const IDENTITY: Self = Self {
        hash: TokenKind::Pound,
        left_brack: TokenKind::OpenBracket,
        spec_ident: "spec",
        left_paren: TokenKind::OpenParen,
        right_paren: TokenKind::CloseParen,
        right_brack: TokenKind::CloseBracket,
    };

    const ENCODED: Self = Self {
        hash: TokenKind::And,
        left_brack: TokenKind::OpenParen,
        spec_ident: "S",
        left_paren: TokenKind::OpenBrace,
        right_paren: TokenKind::CloseBrace,
        right_brack: TokenKind::CloseParen,
    };
}

impl<'a, 'src> SpecAttrTokens<'a, &'src str> {
    /// Split one complete `#[spec(...)]` into borrowed token slices.
    pub(crate) fn from_tokens(tokens: &'a [Token<&'src str>]) -> Option<Self> {
        if tokens.first()?.is_trivia() || tokens.last()?.is_trivia() {
            return None;
        }
        Self::from_tokens_opt(tokens, SpecAttrTokenMapping::IDENTITY)
    }

    /// Match the mapped wrapper and return `#[spec(...)]` tokens with borrowed fields and trivia.
    fn from_tokens_opt(
        tokens: &'a [Token<&'src str>],
        mapping: SpecAttrTokenMapping<&str>,
    ) -> Option<Self> {
        let mut code = (0..tokens.len()).filter(|&i| !tokens[i].is_trivia());
        let hash = code.next()?;
        let left_brack = code.next()?;
        let spec = code.next()?;
        let left_paren = code.next()?;
        let right_brack = code.next_back()?;
        let right_paren = code.next_back()?;
        if tokens[hash].kind != mapping.hash
            || tokens[left_brack].kind != mapping.left_brack
            || tokens[spec].kind != TokenKind::Ident
            || tokens[spec].text != mapping.spec_ident
            || tokens[left_paren].kind != mapping.left_paren
            || tokens[right_paren].kind != mapping.right_paren
            || tokens[right_brack].kind != mapping.right_brack
        {
            return None;
        }

        let fields = &tokens[left_paren + 1..right_paren];
        let mut expected = Vec::new();
        for token in fields {
            match token.text {
                "(" => expected.push(")"),
                "[" => expected.push("]"),
                "{" => expected.push("}"),
                ")" | "]" | "}" if expected.pop() != Some(token.text) => return None,
                _ => {}
            }
        }
        if !expected.is_empty() {
            return None;
        }

        let token = |kind, text| Token { kind, text };
        Some(Self {
            hash: token(TokenKind::Pound, "#"),
            trivia_1: &tokens[hash + 1..left_brack],
            left_brack: token(TokenKind::OpenBracket, "["),
            trivia_2: &tokens[left_brack + 1..spec],
            spec: token(TokenKind::Ident, "spec"),
            trivia_3: &tokens[spec + 1..left_paren],
            left_paren: token(TokenKind::OpenParen, "("),
            fields,
            right_paren: token(TokenKind::CloseParen, ")"),
            trivia_4: &tokens[right_paren + 1..right_brack],
            right_brack: token(TokenKind::CloseBracket, "]"),
        })
    }
}

/// Return `None` for comments between `#` and `[` or between `spec` and `(`:
/// rustfmt can skip the encoded expression to preserve comments in those gaps.
pub(crate) fn format_spec_attribute(
    config: &Config,
    spec_attr: SpecAttrTokens<&str>,
) -> Option<String> {
    if spec_attr
        .trivia_1
        .iter()
        .chain(spec_attr.trivia_3)
        .any(|token| token.kind != TokenKind::Whitespace)
    {
        // When tokens appear in those positions, `rustfmt` will refuses to format the payload.
        // TODO: Revisit this simplification in case if it affects a real use case of Anodized.
        return None;
    }

    let (raw_expr, mangled_lists) = encode_payload(spec_attr);
    let fmt_input = wrap_expr(raw_expr);
    let fmt_output = run_rustfmt(config, fmt_input);
    let formatted_expr = unwrap_expr(config, &fmt_output);
    let formatted_spec = decode_payload(&formatted_expr, &mangled_lists);

    Some(formatted_spec.iter().display_iter().to_string())
}

/// Encode a `spec` attribute's tokens as follows:
///
///   INPUT:  `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS_1 `)` /*4*/ `]`
///   OUTPUT: `&` /*1*/ `(` /*2*/ `S`    /*3*/ `{` FIELDS_2 `}` /*4*/ `)`
///
/// Here FIELDS_1 is the input field tokens, and FIELD_2 is the list-mangled field tokens.
///
/// NOTE: `spec` maps to `S`, leaving room for 3 spaces `rustfmt` adds around `{` and before `}`.
fn encode_payload(spec_attr: SpecAttrTokens<&str>) -> (String, Vec<usize>) {
    let t1 = spec_attr.trivia_1.display_iter();
    let t2 = spec_attr.trivia_2.display_iter();
    let t3 = spec_attr.trivia_3.display_iter();
    let t4 = spec_attr.trivia_4.display_iter();
    // TODO: Handle the list-mangling later.
    let fields = spec_attr.fields.display_iter();
    let mangled_lists = vec![];
    let expr = format!("&{t1}({t2}S{t3}{{{fields}}}{t4})");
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
    let mut tokens = tokenize_file(input).into_iter();
    for expected in ["fn", "f", "(", ")", "{"] {
        let next = tokens.find(|token| !token.is_trivia());
        assert_eq!(next.map(|token| token.text), Some(expected));
    }
    let closing_brace = tokens.rfind(|token| !token.is_trivia());
    assert_eq!(closing_brace.map(|token| token.text), Some("}"));

    let indent = config.nested_indent("");
    let mut body = Vec::with_capacity(tokens.len());
    for token in tokens {
        if token.kind != TokenKind::Whitespace {
            body.push(token);
            continue;
        }

        // Only pieces following a line break can contain the wrapper's indentation.
        for (i, piece) in token.text.split_inclusive(['\r', '\n']).enumerate() {
            let text = if i == 0 {
                piece
            } else {
                piece.strip_prefix(&indent).unwrap_or(piece)
            };
            if !text.is_empty() {
                body.push(Token { text, ..token });
            }
        }
    }
    body
}

/// A top-level group is:
/// - *not* followed by `=`, and
/// - well-formed in terms of parens, brackets, and braces.
fn find_top_level_groups<S>(tokens: &[Token<S>]) -> Vec<&[Token<S>]> {
    todo!()
}

fn run_rustfmt(config: &Config, input: String) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--config"])
        .arg(format!(
            "max_width={},hard_tabs={},tab_spaces={},use_small_heuristics=Max",
            config.max_width, config.hard_tabs, config.tab_spaces
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start rustfmt");
    let written = child
        .stdin
        .take()
        .expect("rustfmt stdin is piped")
        .write_all(input.as_bytes());
    let output = child
        .wait_with_output()
        .expect("failed to wait for rustfmt");
    assert!(
        output.status.success(),
        "rustfmt failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim_end()
    );
    written.expect("failed to write input to rustfmt");
    String::from_utf8(output.stdout).expect("rustfmt output is not UTF-8")
}

/// Map the outer `&(S { ... })` tokens back to `#[spec(...)]`.
fn decode_payload<'a>(tokens: &[Token<&'a str>], mangled_lists: &[usize]) -> Vec<Token<&'a str>> {
    assert!(mangled_lists.is_empty(), "list decoding is not implemented");
    let attr = SpecAttrTokens::from_tokens_opt(tokens, SpecAttrTokenMapping::ENCODED)
        .expect("expected a rustfmt expression of the form &(S { ... })");

    let is_single_line = !attr
        .fields
        .iter()
        .any(|token| token.text.contains(['\r', '\n']));

    // Remove internal padding from single-line struct literals: `S { pure }` becomes `spec(pure)`.
    let fields = if is_single_line {
        let mut fields = attr.fields;
        while let [first, rest @ ..] = fields
            && first.kind == TokenKind::Whitespace
        {
            fields = rest;
        }
        while let [rest @ .., last] = fields
            && last.kind == TokenKind::Whitespace
        {
            fields = rest;
        }
        fields
    } else {
        attr.fields
    };

    [
        &[attr.hash][..],
        attr.trivia_1,
        &[attr.left_brack],
        attr.trivia_2,
        &[attr.spec, attr.left_paren],
        fields,
        &[attr.right_paren],
        attr.trivia_4,
        &[attr.right_brack],
    ]
    .concat()
}
