use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

#[derive(Debug)]
pub(crate) struct Token<'a> {
    pub kind: TokenKind,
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

/// Keep the original text of every token, including trivia.
pub(crate) fn tokenize_file(source: &str) -> Vec<Token<'_>> {
    let input = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut offset = source.len() - input.len() + strip_shebang(input).unwrap_or(0);
    let mut tokens = Vec::new();
    if offset > 0 {
        tokens.push(Token {
            kind: TokenKind::Unknown,
            text: &source[..offset],
        });
    }
    for token in tokenize(&source[offset..], FrontmatterAllowed::Yes) {
        let start = offset;
        offset += token.len as usize;
        tokens.push(Token {
            kind: token.kind,
            text: &source[start..offset],
        });
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_each_nonempty_prefix_as_one_unknown_token() {
        for prefix in ["", "\u{feff}", "#!/bin/tool", "\u{feff}#!/bin/tool"] {
            let source = format!("{prefix}\n#[spec(pure)]");
            let tokens = tokenize_file(&source);
            if prefix.is_empty() {
                assert_eq!(tokens[0].kind, TokenKind::Whitespace);
            } else {
                assert_eq!(tokens[0].kind, TokenKind::Unknown);
                assert_eq!(tokens[0].text, prefix);
            }
            let reconstructed: String = tokens.iter().map(|token| token.text).collect();
            assert_eq!(reconstructed, source);
        }
    }
}
