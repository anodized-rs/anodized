use std::ops::Range;

use ra_ap_rustc_lexer::TokenKind;

use crate::{FormatError, Result, lexer::Token};

#[derive(Debug)]
pub struct SpecAttr<'a> {
    /// Bytes between the payload's opening and closing parentheses.
    pub payload: Range<usize>,
    pub base_indent: &'a str,
    pub tokens: &'a [Token<'a>],
}

fn line_indent(source: &str, offset: usize) -> &str {
    let prefix = source[..offset].trim_start_matches('\u{feff}');
    let line = prefix.rsplit('\n').next().unwrap_or_default();
    &line[..line.find(|c| c != ' ' && c != '\t').unwrap_or(line.len())]
}

pub fn collect_spec_attrs<'a>(
    source: &'a str,
    tokens: &'a [Token<'a>],
) -> Result<Vec<SpecAttr<'a>>> {
    let mut code = tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_trivia())
        .peekable();
    let mut attrs = Vec::new();
    let mut delimiters = Vec::new();
    let mut previous = [(0, ""); 3];
    let mut active_spec = None;

    while let Some((index, token)) = code.next() {
        match token.kind {
            TokenKind::OpenParen => {
                delimiters.push((index, TokenKind::CloseParen));
                if let [(hash, "#"), (_, "["), (_, "spec")] = previous
                    && active_spec.is_none()
                {
                    active_spec = Some((hash, index));
                }
            }
            TokenKind::OpenBracket => delimiters.push((index, TokenKind::CloseBracket)),
            TokenKind::OpenBrace => delimiters.push((index, TokenKind::CloseBrace)),
            TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace => {
                let Some((open, expected)) = delimiters.pop() else {
                    return Err(FormatError::UnmatchedDelimiter(token.start));
                };
                if token.kind != expected {
                    return Err(FormatError::UnmatchedDelimiter(token.start));
                }
                if let Some((hash, paren)) = active_spec
                    && open == paren
                {
                    if code
                        .peek()
                        .is_some_and(|(_, next)| next.kind == TokenKind::CloseBracket)
                    {
                        attrs.push(SpecAttr {
                            payload: tokens[open].start + 1..token.start,
                            tokens: &tokens[open + 1..index],
                            base_indent: line_indent(source, hash),
                        });
                    }
                    active_spec = None;
                }
            }
            _ => {}
        }
        previous.rotate_left(1);
        previous[2] = (token.start, token.text);
    }
    if let Some((open, _)) = delimiters.pop() {
        return Err(FormatError::UnmatchedDelimiter(tokens[open].start));
    }
    Ok(attrs)
}
