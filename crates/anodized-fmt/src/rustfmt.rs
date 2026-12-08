use ra_ap_rustc_lexer::TokenKind;

use crate::{
    Config,
    lexer::{DisplayIter, Token, tokenize_file},
    token_tree::{Group, TokenTree, token_trees},
};

#[cfg(test)]
mod tests;

/// Represents the most generic form of a `spec` attribute's syntax.
///
///   TOKENS: `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS `)` /*4*/ `]`
pub(crate) struct SpecAttr<'a, S> {
    pub hash: Token<S>,
    pub trivia_1: &'a [TokenTree<'a, S>],
    pub left_brack: Token<S>,
    pub trivia_2: &'a [TokenTree<'a, S>],
    pub spec: Token<S>,
    pub trivia_3: &'a [TokenTree<'a, S>],
    /// The complete payload group, including delimiters and trivia.
    pub fields: &'a Group<'a, S>,
    pub trivia_4: &'a [TokenTree<'a, S>],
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

impl<'a, 'src> SpecAttr<'a, &'src str> {
    /// Match one complete `#[spec(...)]` and borrow its payload group and trivia.
    pub(crate) fn from_tokens(trees: &'a [TokenTree<'a, &'src str>]) -> Option<Self> {
        if trees.first()?.is_trivia() || trees.last()?.is_trivia() {
            return None;
        }
        Self::from_tokens_opt(trees, SpecAttrTokenMapping::IDENTITY)
    }

    /// Match the mapped wrapper and return `#[spec(...)]` tokens with borrowed fields and trivia.
    fn from_tokens_opt(
        trees: &'a [TokenTree<'a, &'src str>],
        mapping: SpecAttrTokenMapping<&str>,
    ) -> Option<Self> {
        // Each wrapper level has two non-trivia children: a leaf followed by a group.
        let (hash, bracket) = pair_indices(trees)?;
        let (TokenTree::Leaf(prefix), TokenTree::Group(wrapper)) = (&trees[hash], &trees[bracket])
        else {
            return None;
        };
        let inner = wrapper.children();
        let (spec, fields) = pair_indices(inner)?;
        let (TokenTree::Leaf(ident), TokenTree::Group(payload)) = (&inner[spec], &inner[fields])
        else {
            return None;
        };
        if prefix.kind != mapping.hash
            || wrapper.delimiter() != mapping.left_brack
            || trees[bracket].tokens().last()?.kind != mapping.right_brack
            || ident.kind != TokenKind::Ident
            || ident.text != mapping.spec_ident
            || payload.delimiter() != mapping.left_paren
            || inner[fields].tokens().last()?.kind != mapping.right_paren
        {
            return None;
        }

        let token = |kind, text| Token { kind, text };
        Some(Self {
            hash: token(TokenKind::Pound, "#"),
            trivia_1: &trees[hash + 1..bracket],
            left_brack: token(TokenKind::OpenBracket, "["),
            trivia_2: &inner[..spec],
            spec: token(TokenKind::Ident, "spec"),
            trivia_3: &inner[spec + 1..fields],
            fields: payload,
            trivia_4: &inner[fields + 1..],
            right_brack: token(TokenKind::CloseBracket, "]"),
        })
    }
}

fn pair_indices<S>(trees: &[TokenTree<S>]) -> Option<(usize, usize)> {
    let mut indices = (0..trees.len()).filter(|&i| !trees[i].is_trivia());
    let pair = (indices.next()?, indices.next()?);
    indices.next().is_none().then_some(pair)
}

fn tokens_in<'a, S>(trees: &'a [TokenTree<'a, S>]) -> impl Iterator<Item = &'a Token<S>> + Clone {
    trees.iter().flat_map(TokenTree::tokens)
}

/// Return `None` for comments between `#` and `[` or between `spec` and `(`,
/// or when rustfmt fails to format the encoded expression.
pub(crate) fn format_spec_attribute(
    config: &Config,
    spec_attr: SpecAttr<&str>,
    base_indent: &str,
) -> Option<String> {
    if tokens_in(spec_attr.trivia_1)
        .chain(tokens_in(spec_attr.trivia_3))
        .any(|token| token.kind != TokenKind::Whitespace)
    {
        // When tokens appear in those positions, `rustfmt` will refuses to format the payload.
        // TODO: Revisit this simplification in case if it affects a real use case of Anodized.
        return None;
    }

    let (raw_expr, mangled_lists) = encode_payload(spec_attr);
    let fmt_input = wrap_expr(raw_expr);
    let fmt_output = run_rustfmt(config, fmt_input)?;
    let indent = config.indent();
    let formatted_expr = unwrap_expr(&indent, &fmt_output, base_indent);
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
fn encode_payload(spec_attr: SpecAttr<&str>) -> (String, Vec<usize>) {
    let t1 = tokens_in(spec_attr.trivia_1).display_iter();
    let t2 = tokens_in(spec_attr.trivia_2).display_iter();
    let t3 = tokens_in(spec_attr.trivia_3).display_iter();
    let t4 = tokens_in(spec_attr.trivia_4).display_iter();
    let (fields, mangled_lists) = mangle_lists(spec_attr.fields);
    let fields = fields.display_iter();
    let expr = format!("&{t1}({t2}S{t3}{{{fields}}}{t4})");
    (expr, mangled_lists)
}

/// Rewrite spec lists as Rust blocks for formatting and return the rewritten field tokens.
///
/// The indices identify the rewritten groups so the decoder can restore them after formatting.
/// They count all outermost delimiter groups in source order, starting at zero. For example,
/// `#[cfg(test)] requires: [p(), q()]` yields `[1]` because `[cfg(test)]` is group zero.
///
/// Within each rewritten list, replace each item-separating or trailing comma with `;`.
/// If the item's last non-trivia token is `}`, use `; let _ = ();` so the item boundary
/// survives even when `rustfmt` drops the first semicolon. Apply the same rule after a final
/// item that lacks a trailing comma, before its trailing trivia. Commas within an item,
/// such as those in `f::<A, B>(x, y)`, are copied verbatim.
fn mangle_lists<'a>(fields: &Group<&'a str>) -> (Vec<Token<&'a str>>, Vec<usize>) {
    todo!()
}

/// Wrap the expression in a `fn` to make it a valid input for a Rust parser i.e. `rustfmt`.
fn wrap_expr(input: String) -> String {
    format!("fn f() {{ {input} }}")
}

/// Tokenize the input, undo `wrap_expr`, and replace its indentation with the attribute's.
///
/// Example with an empty base indent:
///
/// ```text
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
/// ```text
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
fn unwrap_expr<'a>(indent: &str, input: &'a str, base_indent: &'a str) -> Vec<Token<&'a str>> {
    let mut tokens = tokenize_file(input).into_iter();
    for expected in ["fn", "f", "(", ")", "{"] {
        let next = tokens.find(|token| !token.is_trivia());
        assert_eq!(next.map(|token| token.text), Some(expected));
    }
    let closing_brace = tokens.rfind(|token| !token.is_trivia());
    assert_eq!(closing_brace.map(|token| token.text), Some("}"));

    let mut body = Vec::with_capacity(tokens.len());
    for token in tokens {
        if token.kind != TokenKind::Whitespace || !token.text.contains(['\r', '\n']) {
            body.push(token);
            continue;
        }

        let mut rest = token.text;
        while let Some(newline) = rest.find(['\r', '\n']) {
            let (line, next) = rest.split_at(newline + 1);
            body.push(Token {
                text: line,
                ..token
            });
            rest = next.strip_prefix(indent).unwrap_or(next);
        }
        // Only the final line of a whitespace token is followed by attribute content.
        if !base_indent.is_empty() {
            body.push(Token {
                text: base_indent,
                ..token
            });
        }
        if !rest.is_empty() {
            body.push(Token {
                text: rest,
                ..token
            });
        }
    }
    body
}

fn run_rustfmt(config: &Config, input: String) -> Option<String> {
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
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let input_written = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(input.as_bytes()).is_ok());
    let output = child.wait_with_output().ok()?;
    if input_written && output.status.success() {
        String::from_utf8(output.stdout).ok()
    } else {
        None
    }
}

/// Map the outer `&(S { ... })` tokens back to `#[spec(...)]`.
fn decode_payload<'a>(tokens: &[Token<&'a str>], mangled_lists: &[usize]) -> Vec<Token<&'a str>> {
    let trees = token_trees(tokens).expect("expected balanced rustfmt output");
    let attr = SpecAttr::from_tokens_opt(&trees, SpecAttrTokenMapping::ENCODED)
        .expect("expected a rustfmt expression of the form &(S { ... })");

    let mut fields = attr.fields.interior();
    let is_single_line = !fields.iter().any(|token| token.text.contains(['\r', '\n']));

    // Remove internal padding from single-line struct literals: `S { pure }` becomes `spec(pure)`.
    if is_single_line {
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
    }

    let mut decoded = vec![attr.hash];
    decoded.extend(tokens_in(attr.trivia_1).cloned());
    decoded.push(attr.left_brack);
    decoded.extend(tokens_in(attr.trivia_2).cloned());
    decoded.push(attr.spec);
    decoded.push(Token {
        kind: TokenKind::OpenParen,
        text: "(",
    });
    decoded.extend_from_slice(fields);
    decoded.push(Token {
        kind: TokenKind::CloseParen,
        text: ")",
    });
    decoded.extend(tokens_in(attr.trivia_4).cloned());
    decoded.push(attr.right_brack);
    decoded
}
