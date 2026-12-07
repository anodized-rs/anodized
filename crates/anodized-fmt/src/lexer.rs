use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

#[derive(Debug)]
pub(crate) struct Token<'a> {
    pub kind: TokenKind,
    pub start: usize,
    pub text: &'a str,
}

impl Token<'_> {
    pub fn is_trivia(&self) -> bool {
        matches!(
            self.kind,
            TokenKind::Whitespace
                | TokenKind::LineComment { doc_style: None }
                | TokenKind::BlockComment {
                    doc_style: None,
                    ..
                }
        )
    }
}

/// Keep trivia and source offsets so consumers can use slices of the same tokens.
pub(crate) fn tokenize_file(source: &str) -> Vec<Token<'_>> {
    let input = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut offset = source.len() - input.len() + strip_shebang(input).unwrap_or(0);
    tokenize(&source[offset..], FrontmatterAllowed::Yes)
        .map(|token| {
            let start = offset;
            offset += token.len as usize;
            Token {
                kind: token.kind,
                start,
                text: &source[start..offset],
            }
        })
        .collect()
}
