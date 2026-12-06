use std::ops::Range;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

use crate::{FormatError, Result};

#[derive(Debug)]
pub struct SpecAttr {
    /// Bytes between the payload's opening and closing parentheses.
    pub payload: Range<usize>,
    pub base_indent: ParentIndent,
}

#[derive(Debug, Default)]
pub struct ParentIndent {
    tabs: usize,
    spaces: usize,
}

impl ParentIndent {
    fn at(source: &str, offset: usize) -> Self {
        let prefix = source[..offset].trim_start_matches('\u{feff}');
        let line = prefix.rsplit('\n').next().unwrap_or_default();
        let mut indent = Self::default();
        for byte in line.bytes() {
            match byte {
                b'\t' => indent.tabs += 1,
                b' ' => indent.spaces += 1,
                _ => break,
            }
        }
        indent
    }

    pub fn total_spaces(&self, tab_width: usize) -> usize {
        self.tabs * tab_width + self.spaces
    }
}

struct Token<'a> {
    text: &'a str,
    start: usize,
    /// Index of the matching close for an opening delimiter, otherwise its own index.
    end: usize,
}

/// Index balanced groups once so discovery can skip whole attribute and macro bodies.
fn lex(source: &str) -> Result<Vec<Token<'_>>> {
    let input = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut offset = source.len() - input.len() + strip_shebang(input).unwrap_or(0);
    let mut tokens = Vec::<Token>::new();
    let mut stack = Vec::new();
    for token in tokenize(&source[offset..], FrontmatterAllowed::Yes) {
        let start = offset;
        offset += token.len as usize;
        if matches!(
            token.kind,
            TokenKind::Whitespace
                | TokenKind::LineComment { doc_style: None }
                | TokenKind::BlockComment {
                    doc_style: None,
                    ..
                }
        ) {
            continue;
        }
        let text = &source[start..offset];
        let index = tokens.len();
        match text {
            "(" => stack.push((index, ")")),
            "[" => stack.push((index, "]")),
            "{" => stack.push((index, "}")),
            ")" | "]" | "}" => {
                let Some((open, expected)) = stack.pop() else {
                    return Err(FormatError::UnmatchedDelimiter(start));
                };
                if text != expected {
                    return Err(FormatError::UnmatchedDelimiter(start));
                }
                tokens[open].end = index;
            }
            _ => {}
        }
        tokens.push(Token {
            text,
            start,
            end: index,
        });
    }
    if let Some((open, _)) = stack.pop() {
        return Err(FormatError::UnmatchedDelimiter(tokens[open].start));
    }
    Ok(tokens)
}

fn can_name_macro(text: &str) -> bool {
    // These keywords can precede an expression starting with unary `!`.
    !matches!(
        text,
        "if" | "while"
            | "match"
            | "return"
            | "break"
            | "yield"
            | "in"
            | "move"
            | "become"
            | "mut"
            | "const"
            | "as"
    ) && ra_ap_rustc_lexer::is_ident(text.strip_prefix("r#").unwrap_or(text))
}

pub fn collect_spec_attrs_in_file(source: &str) -> Result<Vec<SpecAttr>> {
    let tokens = lex(source)?;
    let mut attrs = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i..] {
            [hash, bracket, ..] if hash.text == "#" && bracket.text == "[" => {
                let close = bracket.end;
                if let [name, args, ..] = &tokens[i + 2..close]
                    && name.text == "spec"
                    && args.text == "("
                    && args.end + 1 == close
                {
                    attrs.push(SpecAttr {
                        payload: args.start + 1..tokens[args.end].start,
                        base_indent: ParentIndent::at(source, hash.start),
                    });
                }
                i = close + 1;
            }
            [hash, bang, body, ..] if hash.text == "#" && bang.text == "!" && body.text == "[" => {
                i = body.end + 1;
            }
            [name, bang, body, ..]
                if bang.text == "!"
                    && matches!(body.text, "(" | "[" | "{")
                    && can_name_macro(name.text) =>
            {
                i = body.end + 1;
            }
            [rules, bang, _name, body, ..]
                if rules.text == "macro_rules"
                    && bang.text == "!"
                    && matches!(body.text, "(" | "[" | "{") =>
            {
                i = body.end + 1;
            }
            [kw, _name, group, ..] if kw.text == "macro" && matches!(group.text, "(" | "{") => {
                i = group.end + 1;
                if group.text == "("
                    && let Some(body) = tokens.get(i)
                    && body.text == "{"
                {
                    i = body.end + 1;
                }
            }
            _ => i += 1,
        }
    }
    Ok(attrs)
}
