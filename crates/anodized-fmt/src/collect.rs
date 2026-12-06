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

pub fn collect_spec_attrs_in_file(source: &str) -> Result<Vec<SpecAttr>> {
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
                            base_indent: ParentIndent::at(source, hash),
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
