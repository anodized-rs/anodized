use std::ops::Range;

use ra_ap_rustc_lexer::TokenKind;

use crate::{FormatError, Result, lexer::Token};

#[derive(Debug)]
pub struct SpecAttr<'a> {
    /// Bytes from the opening `#` through the closing `]`.
    pub range: Range<usize>,
    pub tokens: &'a [Token<&'a str>],
}

pub fn collect_spec_attrs<'a>(tokens: &'a [Token<&'a str>]) -> Result<Vec<SpecAttr<'a>>> {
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
    let mut previous = [(0, 0, ""); 3];
    let mut active_spec = None;

    while let Some((index, start, token)) = code.next() {
        match token.kind {
            TokenKind::OpenParen => {
                delimiters.push((start, TokenKind::CloseParen));
                if let [(hash_index, hash, "#"), (_, _, "["), (_, _, "spec")] = previous
                    && active_spec.is_none()
                {
                    active_spec = Some((hash_index, hash, start));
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
                if let Some((hash_index, hash, paren)) = active_spec
                    && open == paren
                {
                    if let Some(&(bracket_index, bracket_start, bracket)) = code.peek()
                        && bracket.kind == TokenKind::CloseBracket
                    {
                        attrs.push(SpecAttr {
                            range: hash..bracket_start + bracket.text.len(),
                            tokens: &tokens[hash_index..=bracket_index],
                        });
                    }
                    active_spec = None;
                }
            }
            _ => {}
        }
        previous.rotate_left(1);
        previous[2] = (index, start, token.text);
    }
    if let Some((open, _)) = delimiters.pop() {
        return Err(FormatError::UnmatchedDelimiter(open));
    }
    Ok(attrs)
}
