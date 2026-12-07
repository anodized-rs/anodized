use std::ops::Range;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

use crate::{FormatError, Result};

#[derive(Debug)]
pub struct SpecAttr<'a> {
    /// Bytes between the payload's opening and closing parentheses.
    pub payload: Range<usize>,
    pub base_indent: &'a str,
}

fn line_indent(source: &str, offset: usize) -> &str {
    let prefix = source[..offset].trim_start_matches('\u{feff}');
    let line = prefix.rsplit('\n').next().unwrap_or_default();
    &line[..line.find(|c| c != ' ' && c != '\t').unwrap_or(line.len())]
}

/// Yield the byte position and original spelling of each non-trivia token.
fn tokens(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let input = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut offset = source.len() - input.len() + strip_shebang(input).unwrap_or(0);
    tokenize(&source[offset..], FrontmatterAllowed::Yes).filter_map(move |token| {
        let start = offset;
        offset += token.len as usize;
        match token.kind {
            TokenKind::Whitespace
            | TokenKind::LineComment { doc_style: None }
            | TokenKind::BlockComment {
                doc_style: None, ..
            } => None,
            _ => Some((start, &source[start..offset])),
        }
    })
}

pub fn collect_spec_attrs_in_file(source: &str) -> Result<Vec<SpecAttr<'_>>> {
    let mut tokens = tokens(source).peekable();
    let mut attrs = Vec::new();
    let mut delimiters = Vec::new();
    let mut previous = [(0, ""); 3];
    let mut active_spec = None;

    while let Some((start, text)) = tokens.next() {
        match text {
            "(" => {
                delimiters.push((start, ")"));
                if let [(hash, "#"), (_, "["), (_, "spec")] = previous
                    && active_spec.is_none()
                {
                    active_spec = Some((hash, start));
                }
            }
            "[" => delimiters.push((start, "]")),
            "{" => delimiters.push((start, "}")),
            ")" | "]" | "}" => {
                let Some((open, expected)) = delimiters.pop() else {
                    return Err(FormatError::UnmatchedDelimiter(start));
                };
                if text != expected {
                    return Err(FormatError::UnmatchedDelimiter(start));
                }
                if let Some((hash, paren)) = active_spec
                    && open == paren
                {
                    if matches!(tokens.peek(), Some((_, "]"))) {
                        attrs.push(SpecAttr {
                            payload: open + 1..start,
                            base_indent: line_indent(source, hash),
                        });
                    }
                    active_spec = None;
                }
            }
            _ => {}
        }
        previous.rotate_left(1);
        previous[2] = (start, text);
    }
    if let Some((open, _)) = delimiters.pop() {
        return Err(FormatError::UnmatchedDelimiter(open));
    }
    Ok(attrs)
}
