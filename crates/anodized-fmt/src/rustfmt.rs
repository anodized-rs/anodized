use std::{cmp::Ordering, ops::Range};

use ra_ap_rustc_lexer::TokenKind;

use crate::{
    Config,
    lexer::{DisplayIter, Token, tokenize_file},
    token_tree::{Group, TokenTree, token_trees},
};

#[cfg(test)]
mod test_comments;
#[cfg(test)]
mod test_layouts;
#[cfg(test)]
mod test_lists;
#[cfg(test)]
mod test_util;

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

/// Return `None` when formatting fails.
pub(crate) fn format_spec_attribute(
    config: &Config,
    spec_attr: SpecAttr<&str>,
    base_indent: &str,
) -> Option<String> {
    let (encoded_input, closure_body_list_indices) = encode_payload(spec_attr);
    let wrapped_input = wrap_expr(&encoded_input);

    // The expression starts one indent into the synthetic function.
    let max_width_override = config
        .max_width
        .saturating_add(config.tab_spaces)
        .saturating_sub(config.count_indent_width(base_indent));
    let wrapped_output = run_rustfmt(config, max_width_override, wrapped_input)?;

    let (detected_indent, unwrapped_output) = unwrap_expr(&wrapped_output);
    if compare_tokens(&encoded_input, &unwrapped_output).is_eq() {
        // Bail early when `rustfmt` leaves the input unchanged.
        return None;
    }
    let unindented_output = unindent_multi_line_tokens(detected_indent, &unwrapped_output);
    let decoded_output = decode_payload(&unindented_output, &closure_body_list_indices)?;

    let reindented_output = indent_multi_line_tokens(base_indent, &decoded_output);

    Some(reindented_output.iter().display_iter().to_string())
}

fn compare_tokens(left: &[Token<&str>], right: &[Token<&str>]) -> Ordering {
    let left_bytes = left.iter().flat_map(|token| token.text.bytes());
    let right_bytes = right.iter().flat_map(|token| token.text.bytes());
    left_bytes.cmp(right_bytes)
}

fn run_rustfmt(config: &Config, max_width_override: usize, input: String) -> Option<String> {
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

/// Translate a `spec` attribute's tokens as follows:
///
///   INPUT:  `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS `)` /*4*/ `]`
///   OUTPUT: `&` /*1*/ `(` /*2*/ `S`    /*3*/ `{` FIELDS `}` /*4*/ `)`
///
/// NOTE: `spec` maps to `S`, leaving room for 3 spaces `rustfmt` may add around `{` and before `}`.
fn encode_payload<'a>(spec_attr: SpecAttr<&'a str>) -> (Vec<Token<&'a str>>, Vec<usize>) {
    let (fields, closure_lists) = mangle_lists(spec_attr.fields);
    let token = |kind, text| Token { kind, text };
    let mut encoded = vec![token(TokenKind::And, "&")];
    encoded.extend(tokens_in(spec_attr.trivia_1).cloned());
    encoded.push(token(TokenKind::OpenParen, "("));
    encoded.extend(tokens_in(spec_attr.trivia_2).cloned());
    encoded.push(token(TokenKind::Ident, "S"));
    encoded.extend(tokens_in(spec_attr.trivia_3).cloned());
    encoded.push(token(TokenKind::OpenBrace, "{"));
    encoded.extend(fields);
    encoded.push(token(TokenKind::CloseBrace, "}"));
    encoded.extend(tokens_in(spec_attr.trivia_4).cloned());
    encoded.push(token(TokenKind::CloseParen, ")"));
    (encoded, closure_lists)
}

/// Translate the encoded `&(S { ... })` back to `#[spec(...)]`, unmangling field value lists.
fn decode_payload<'a>(
    tokens: &[Token<&'a str>],
    closure_body_list_idxs: &[usize],
) -> Option<Vec<Token<&'a str>>> {
    let trees = token_trees(tokens).expect("expected balanced rustfmt output");
    let attr = SpecAttr::from_tokens_opt(&trees, SpecAttrTokenMapping::ENCODED)
        .expect("expected an encoded &(S { ... }) expression");

    let mut fields = demangle_lists(attr.fields, closure_body_list_idxs)?;
    let is_single_line = !fields.iter().any(|token| token.text.contains(['\r', '\n']));

    // Remove internal padding from single-line struct literals: `S { pure }` becomes `spec(pure)`.
    if is_single_line {
        let leading = fields
            .iter()
            .take_while(|token| token.kind == TokenKind::Whitespace)
            .count();
        fields.drain(..leading);
        while fields
            .last()
            .is_some_and(|token| token.kind == TokenKind::Whitespace)
        {
            fields.pop();
        }
    }

    let mut decoded = vec![attr.hash];
    decoded.extend(tokens_in(attr.trivia_1).cloned());
    decoded.push(attr.left_brack);
    decoded.extend(tokens_in(attr.trivia_2).cloned());
    decoded.push(attr.spec);
    decoded.extend(
        tokens_in(attr.trivia_3)
            .skip_while(|token| token.kind == TokenKind::Whitespace)
            .cloned(),
    );
    while decoded.last()?.kind == TokenKind::Whitespace {
        decoded.pop();
    }
    // A final line comment needs its newline before the opening parenthesis.
    if matches!(decoded.last()?.kind, TokenKind::LineComment { .. }) {
        decoded.push(Token {
            kind: TokenKind::Whitespace,
            text: "\n",
        });
    }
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

    Some(decoded)
}

/// Unindent the tokens after the first line break by trimming `indent_prefix` from each line.
fn unindent_multi_line_tokens<'a>(
    indent_prefix: &str,
    tokens: &[Token<&'a str>],
) -> Vec<Token<&'a str>> {
    replace_line_indent(tokens, indent_prefix, "")
}

/// Indent the tokens after the first line break by adding `indent_prefix` to each line.
fn indent_multi_line_tokens<'a>(
    indent_prefix: &'a str,
    tokens: &[Token<&'a str>],
) -> Vec<Token<&'a str>> {
    replace_line_indent(tokens, "", indent_prefix)
}

/// Adjust the indent after a line break in whitespace, preserving blank lines and literal contents.
fn replace_line_indent<'a>(
    tokens: &[Token<&'a str>],
    from: &str,
    to: &'a str,
) -> Vec<Token<&'a str>> {
    if from == to {
        return tokens.to_vec();
    }
    let mut output = Vec::with_capacity(tokens.len());
    for token in tokens {
        if token.kind == TokenKind::Whitespace
            && let Some(last_break) = token.text.rfind(['\r', '\n'])
        {
            let (lines, indent) = token.text.split_at(last_break + 1);
            if let Some(rest) = indent.strip_prefix(from) {
                for text in [lines, to, rest] {
                    if !text.is_empty() {
                        output.push(Token { text, ..*token });
                    }
                }
                continue;
            }
        }
        output.push(token.clone());
    }
    output
}

/// Wrap the input tokens in a `fn f() { ... }` for `rustfmt` to format.
fn wrap_expr(tokens: &[Token<&str>]) -> String {
    let expr = tokens.display_iter();
    format!("fn f() {{\n{expr}\n}}\n")
}

/// Extract the expression from the `fn f() { ... }` and measure the indent before its first token.
fn unwrap_expr(text: &str) -> (&str, Vec<Token<&str>>) {
    let tokens = tokenize_file(text);
    let trees = token_trees(&tokens).expect("expected balanced rustfmt output");
    let Some(TokenTree::Group(body)) = trees.iter().rfind(|tree| !tree.is_trivia()) else {
        panic!("expected a function body");
    };
    let mut expr = body.interior();
    let mut indent = "";
    if let [leading, rest @ ..] = expr
        && leading.kind == TokenKind::Whitespace
    {
        indent = leading
            .text
            .rsplit_once(['\r', '\n'])
            .map_or("", |(_, indent)| indent);
        expr = rest;
    }
    if let [rest @ .., trailing] = expr
        && trailing.kind == TokenKind::Whitespace
    {
        expr = rest;
    }
    (indent, expr.to_vec())
}

/// Force a field list onto multiple lines if it contains a non-trivia token or a line break.
///
/// Insert `_,\n//\n` just after the `[` so the marker comment starts on its own line.
/// Split every closure-body list, including empty ones, and record its index among all field lists.
fn mangle_lists<'a>(fields: &Group<&'a str>) -> (Vec<Token<&'a str>>, Vec<usize>) {
    let tokens = fields.interior();
    let mut output = Vec::with_capacity(tokens.len());
    let mut closure_body_lists_idxs = Vec::new();
    let mut copied = 0;

    let marker = tokenize_file("_,\n//\n");
    // Give the closure a multiline block and move its list into a second field.
    let closure_body = tokenize_file("{\n// list\n},");

    for (index, (header, list)) in field_lists(fields).enumerate() {
        let prefix = &tokens[header.end..list.start];
        output.extend_from_slice(&tokens[copied..list.start]);
        if let Some(closure_start) = prefix.iter().position(|token| !token.is_trivia()) {
            closure_body_lists_idxs.push(index);
            output.extend_from_slice(&closure_body);
            output.extend_from_slice(&tokens[header.start..header.end + closure_start]);
        }
        output.push(tokens[list.start].clone());
        let interior = &tokens[list.start + 1..list.end - 1];
        if interior
            .iter()
            .any(|token| !token.is_trivia() || token.text.contains(['\r', '\n']))
        {
            output.extend_from_slice(&marker);
        }
        copied = list.start + 1;
    }
    output.extend_from_slice(&tokens[copied..]);

    (output, closure_body_lists_idxs)
}

/// Inverse of `mangle_lists`.
fn demangle_lists<'a>(
    fields: &Group<&'a str>,
    closure_body_list_idxs: &[usize],
) -> Option<Vec<Token<&'a str>>> {
    let tokens = fields.interior();
    let mut output = Vec::with_capacity(tokens.len());
    let mut copied = 0;
    let mut closure_body_list_idxs = closure_body_list_idxs.iter().copied().peekable();
    for (index, (header, list)) in field_lists(fields).enumerate() {
        let bracket_end = list.start + 1;
        if closure_body_list_idxs.next_if_eq(&index).is_some() {
            // Keep the first field through its closure header, then take the second field's list.
            let mut first_field = tokens.get(copied..header.start)?.iter();
            let has_placeholder = first_field
                .by_ref()
                .rev()
                .filter(|token| token.kind != TokenKind::Whitespace)
                .map(|token| token.text)
                .take(4)
                .eq([",", "}", "// list", "{"]);
            if !has_placeholder {
                return None;
            }
            output.extend_from_slice(first_field.as_slice());
            output.push(tokens[bracket_end - 1].clone());
        } else {
            output.extend_from_slice(&tokens[copied..bracket_end]);
        }
        copied = bracket_end;

        let interior = &tokens[bracket_end..list.end - 1];
        let mut rest = interior.iter();
        let formatted = interior
            .first()
            .is_some_and(|first| first.kind == TokenKind::Whitespace && first.text.contains('\n'));
        let has_marker = rest
            .by_ref()
            .filter(|token| token.kind != TokenKind::Whitespace)
            .map(|token| token.text.strip_suffix('\r').unwrap_or(token.text))
            .take(3)
            .eq(["_", ",", "//"]);
        if !has_marker {
            continue;
        }
        let whitespace = rest.next()?;
        let after_marker = whitespace.text.strip_prefix('\n')?;
        // A formatted list needs one newline before its first item or comment.
        // Remove the marker's terminator when rustfmt kept both newlines, or copied it verbatim.
        let text = if formatted && !after_marker.contains('\n') {
            whitespace.text
        } else {
            after_marker
        };
        if !text.is_empty() {
            output.push(Token {
                text,
                ..*whitespace
            });
        }
        copied += interior.len() - rest.as_slice().len();
    }
    output.extend_from_slice(&tokens[copied..]);
    closure_body_list_idxs.next().is_none().then_some(output)
}

/// Yield token ranges for each field header (through the colon) and its bracketed list.
fn field_lists(fields: &Group<&str>) -> impl Iterator<Item = (Range<usize>, Range<usize>)> {
    let children = fields.children();
    let mut field_start = 0;
    let mut offset = 0;
    let mut skip_until = 0;
    children.iter().enumerate().filter_map(move |(i, tree)| {
        let child = tree.tokens();
        offset += child.len();
        match child[0].kind {
            TokenKind::Colon if offset > skip_until => {
                let list = field_list_range(&children[i + 1..], offset)?;
                // Colons in a typed closure parameter belong to this field.
                skip_until = list.start;
                Some((field_start..offset, list))
            }
            TokenKind::Comma => {
                field_start = offset;
                None
            }
            _ => None,
        }
    })
}

/// Return the range of the bracketed list within the field group's tokens.
/// The list may be the entire value or the body of a closure.
fn field_list_range(value: &[TokenTree<&str>], offset: usize) -> Option<Range<usize>> {
    let mut trees = value
        .iter()
        .enumerate()
        .filter(|(_, tree)| !tree.is_trivia())
        .peekable();
    if trees.peek()?.1.tokens()[0].kind != TokenKind::OpenBracket {
        for qualifier in ["async", "move"] {
            trees.next_if(|(_, tree)| tree.tokens()[0].text == qualifier);
        }
        trees.next_if(|(_, tree)| tree.tokens()[0].kind == TokenKind::Or)?;
        if trees.next()?.1.tokens()[0].kind == TokenKind::Or {
            return None;
        }
        trees.find(|(_, tree)| tree.tokens()[0].kind == TokenKind::Or)?;
    }
    let (index, TokenTree::Group(list)) = trees.next()? else {
        return None;
    };
    if list.delimiter() != TokenKind::OpenBracket
        || trees
            .next()
            .is_some_and(|(_, next)| next.tokens()[0].kind != TokenKind::Comma)
    {
        return None;
    }
    let start = offset
        + value[..index]
            .iter()
            .map(|tree| tree.tokens().len())
            .sum::<usize>();
    Some(start..start + value[index].tokens().len())
}
