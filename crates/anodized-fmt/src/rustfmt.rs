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
    pub hash_is_m_bang: bool,
    pub left_brack: TokenKind,
    pub spec_ident: S,
    pub left_paren: TokenKind,
    pub right_paren: TokenKind,
    pub right_brack: TokenKind,
}

impl SpecAttrTokenMapping<&'static str> {
    const IDENTITY: Self = Self {
        hash_is_m_bang: false,
        left_brack: TokenKind::OpenBracket,
        spec_ident: "spec",
        left_paren: TokenKind::OpenParen,
        right_paren: TokenKind::CloseParen,
        right_brack: TokenKind::CloseBracket,
    };

    const ENCODED: Self = Self {
        hash_is_m_bang: true,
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
        let (trees, prefix_kind) = if mapping.hash_is_m_bang {
            let end = trees.iter().rposition(|tree| !tree.is_trivia())?;
            let [TokenTree::Leaf(name), call @ .., TokenTree::Leaf(semi)] = &trees[..=end] else {
                return None;
            };
            if name.kind != TokenKind::Ident || name.text != "m" || semi.kind != TokenKind::Semi {
                return None;
            }
            (call, TokenKind::Bang)
        } else {
            (trees, TokenKind::Pound)
        };
        let (prefix_index, bracket) = pair_indices(trees)?;
        let (TokenTree::Leaf(prefix), TokenTree::Group(wrapper)) =
            (&trees[prefix_index], &trees[bracket])
        else {
            return None;
        };
        let inner = wrapper.children();
        let (spec, fields) = pair_indices(inner)?;
        let (TokenTree::Leaf(ident), TokenTree::Group(payload)) = (&inner[spec], &inner[fields])
        else {
            return None;
        };
        if prefix.kind != prefix_kind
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
            trivia_1: &trees[prefix_index + 1..bracket],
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

    let fmt_input = encode_payload(spec_attr);
    let max_width_override = config
        .max_width
        .saturating_sub(config.count_indent_width(base_indent));
    let fmt_output = run_rustfmt(config, fmt_input, max_width_override)?;
    let formatted_spec = decode_payload(&fmt_output, base_indent);

    Some(formatted_spec.iter().display_iter().to_string())
}

/// Encode a `spec` attribute's tokens as follows:
///
///   INPUT:   `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS `)` /*4*/ `]`
///   OUTPUT: `m!` /*1*/ `(` /*2*/ `S`    /*3*/ `{` FIELDS `}` /*4*/ `);`
///
/// NOTE: `spec` maps to `S`, leaving room for 3 spaces `rustfmt` adds around `{` and before `}`.
fn encode_payload(spec_attr: SpecAttr<&str>) -> String {
    let t1 = tokens_in(spec_attr.trivia_1).display_iter();
    let t2 = tokens_in(spec_attr.trivia_2).display_iter();
    let t3 = tokens_in(spec_attr.trivia_3).display_iter();
    let t4 = tokens_in(spec_attr.trivia_4).display_iter();
    let fields = mangle_lists(spec_attr.fields).display_iter();
    format!("m!{t1}({t2}S{t3}{{{fields}}}{t4});")
}

/// Ensure that a non-empty list occupying a whole field value will be broken into multiple lines.
///
/// The trick is to insert `_, //\n` (an ident followed by a line comment) just after the `[`.
/// Add a missing terminal comma before any trailing trivia so rustfmt sees it in the macro input.
/// On the decoding side, that marker can be safely removed from the beginning of a top-level list.
fn mangle_lists<'a>(fields: &Group<&'a str>) -> Vec<Token<&'a str>> {
    let marker = tokenize_file("_,//\n");
    let mut output = Vec::with_capacity(fields.interior().len());
    let children = fields.children();
    for (index, tree) in children.iter().enumerate() {
        let tokens = tree.tokens();
        if is_field_list(children, index)
            && let Some(last) = find_last_non_trivial_token(&tokens[..tokens.len() - 1])
        {
            output.push(tokens[0].clone());
            output.extend_from_slice(&marker);
            output.extend_from_slice(&tokens[1..=last]);
            if tokens[last].kind != TokenKind::Comma {
                output.push(Token {
                    kind: TokenKind::Comma,
                    text: ",",
                });
            }
            output.extend_from_slice(&tokens[last + 1..]);
        } else {
            output.extend_from_slice(tokens);
        }
    }
    output
}

/// Match a non-empty bracket group between a field's colon and its comma or the end of the fields.
fn is_field_list(children: &[TokenTree<&str>], index: usize) -> bool {
    let TokenTree::Group(group) = &children[index] else {
        return false;
    };
    group.delimiter() == TokenKind::OpenBracket
        && children[..index]
            .iter()
            .rev()
            .find(|tree| !tree.is_trivia())
            .is_some_and(|tree| tree.tokens()[0].kind == TokenKind::Colon)
        && children[index + 1..]
            .iter()
            .find(|tree| !tree.is_trivia())
            .is_none_or(|tree| tree.tokens()[0].kind == TokenKind::Comma)
}

fn find_last_non_trivial_token<S>(tokens: &[Token<S>]) -> Option<usize> {
    tokens.iter().rposition(|token| !token.is_trivia())
}

fn run_rustfmt(config: &Config, input: String, max_width_override: usize) -> Option<String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--config"])
        .arg(format!(
            "max_width={max_width_override},hard_tabs={},tab_spaces={},use_small_heuristics=Max",
            config.hard_tabs, config.tab_spaces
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

/// Apply the source indentation and map `m!(S { ... });` back to `#[spec(...)]`.
fn decode_payload<'a>(input: &'a str, base_indent: &'a str) -> Vec<Token<&'a str>> {
    let mut tokens = Vec::new();
    for token in tokenize_file(input) {
        if token.kind == TokenKind::Whitespace
            && !base_indent.is_empty()
            && let Some(newline) = token.text.rfind(['\r', '\n'])
        {
            let (lines, indent) = token.text.split_at(newline + 1);
            tokens.push(Token {
                text: lines,
                ..token
            });
            tokens.push(Token {
                text: base_indent,
                ..token
            });
            if !indent.is_empty() {
                tokens.push(Token {
                    text: indent,
                    ..token
                });
            }
        } else {
            tokens.push(token);
        }
    }
    let trees = token_trees(&tokens).expect("expected balanced rustfmt output");
    let attr = SpecAttr::from_tokens_opt(&trees, SpecAttrTokenMapping::ENCODED)
        .expect("expected a rustfmt macro invocation of the form m!(S { ... });");

    let mut fields = demangle_lists(attr.fields);
    let is_single_line = !fields.iter().any(|token| token.text.contains(['\r', '\n']));

    // Remove internal padding from single-line struct literals: `S { pure }` becomes `spec(pure)`.
    if is_single_line {
        let leading = fields
            .iter()
            .take_while(|token| token.kind == TokenKind::Whitespace)
            .count();
        fields.drain(..leading);
        trim_end_padding(&mut fields);
    }

    if let Some(last) = fields.iter().rposition(|token| !token.is_trivia()) {
        let has_comma = fields[last].kind == TokenKind::Comma;
        if is_single_line && has_comma {
            fields.remove(last);
            trim_end_padding(&mut fields);
        } else if !is_single_line && !has_comma {
            fields.insert(
                last + 1,
                Token {
                    kind: TokenKind::Comma,
                    text: ",",
                },
            );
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
    decoded.extend(fields);
    decoded.push(Token {
        kind: TokenKind::CloseParen,
        text: ")",
    });
    decoded.extend(tokens_in(attr.trivia_4).cloned());
    decoded.push(attr.right_brack);
    decoded
}

fn trim_end_padding(fields: &mut Vec<Token<&str>>) {
    while fields
        .last()
        .is_some_and(|token| token.kind == TokenKind::Whitespace)
    {
        fields.pop();
    }
}

/// The inverse of `mangle_lists`.
fn demangle_lists<'a>(fields: &Group<&'a str>) -> Vec<Token<&'a str>> {
    let mut output = Vec::with_capacity(fields.interior().len());
    let children = fields.children();
    for (index, tree) in children.iter().enumerate() {
        let tokens = tree.tokens();
        if is_field_list(children, index) {
            let mut rest = tokens[1..].iter();
            let has_marker = rest
                .by_ref()
                .filter(|token| token.kind != TokenKind::Whitespace)
                .map(|token| token.text)
                .take(3)
                .eq(["_", ",", "//"]);
            if has_marker {
                output.push(tokens[0].clone());
                output.extend_from_slice(rest.as_slice());
                continue;
            }
        }
        output.extend_from_slice(tokens);
    }
    output
}
