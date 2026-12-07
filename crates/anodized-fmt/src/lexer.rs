use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

/// Pair each lexer token with its original source text, including trivia.
pub(crate) fn lex(
    mut source: &str,
    frontmatter: FrontmatterAllowed,
) -> impl Iterator<Item = (TokenKind, &str)> {
    tokenize(source, frontmatter).map(move |token| {
        let (text, rest) = source.split_at(token.len as usize);
        source = rest;
        (token.kind, text)
    })
}
