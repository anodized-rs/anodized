use std::ops::Range;

use ra_ap_rustc_lexer::TokenKind;

use crate::{FormatError, Result, lexer::Token};

#[derive(Debug)]
pub struct SpecAttr<'a> {
    /// Bytes between the payload's opening and closing parentheses.
    pub payload: Range<usize>,
    pub base_indent: &'a str,
    pub tokens: &'a [Token<&'a str>],
}

fn line_indent(source: &str, offset: usize) -> &str {
    let prefix = source[..offset].trim_start_matches('\u{feff}');
    let line = prefix.rsplit('\n').next().unwrap_or_default();
    &line[..line.find(|c| c != ' ' && c != '\t').unwrap_or(line.len())]
}

pub fn collect_spec_attrs<'a>(
    source: &'a str,
    tokens: &'a [Token<&'a str>],
) -> Result<Vec<SpecAttr<'a>>> {
    let mut offset = 0;
    let mut code = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            let start = offset;
            offset += token.text.len();
            (!token.is_trivia()).then_some((index, start, token))
        })
        .peekable();
    let mut attrs = Vec::new();
    let mut delimiters = Vec::new();
    let mut previous = [(0, ""); 3];
    let mut active_spec = None;

    while let Some((index, start, token)) = code.next() {
        match token.kind {
            TokenKind::OpenParen => {
                delimiters.push((start, TokenKind::CloseParen));
                if let [(hash, "#"), (_, "["), (_, "spec")] = previous
                    && active_spec.is_none()
                {
                    active_spec = Some((hash, start, index));
                }
            }
            TokenKind::OpenBracket => delimiters.push((start, TokenKind::CloseBracket)),
            TokenKind::OpenBrace => delimiters.push((start, TokenKind::CloseBrace)),
            TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => {
                let Some((open, expected)) = delimiters.pop() else {
                    return Err(FormatError::UnmatchedDelimiter(start));
                };
                if token.kind != expected {
                    return Err(FormatError::UnmatchedDelimiter(start));
                }
                if let Some((hash, paren, paren_index)) = active_spec
                    && open == paren
                {
                    if code
                        .peek()
                        .is_some_and(|(_, _, next)| next.kind == TokenKind::CloseBracket)
                    {
                        attrs.push(SpecAttr {
                            payload: open + 1..start,
                            tokens: &tokens[paren_index + 1..index],
                            base_indent: line_indent(source, hash),
                        });
                    }
                    active_spec = None;
                }
            }
            _ => {}
        }
        previous.rotate_left(1);
        previous[2] = (start, token.text);
    }
    if let Some((open, _)) = delimiters.pop() {
        return Err(FormatError::UnmatchedDelimiter(open));
    }
    Ok(attrs)
}
