use std::fmt;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

#[derive(Clone, Debug)]
pub(crate) struct Token<S> {
    pub kind: TokenKind,
    pub text: S,
}

impl<S: fmt::Display> fmt::Display for Token<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.text.fmt(f)
    }
}

pub(crate) trait DisplayIter {
    /// Display the items in order, without adding separators.
    fn display_iter(self) -> impl fmt::Display;
}

impl<I> DisplayIter for I
where
    I: IntoIterator<Item: fmt::Display, IntoIter: Clone>,
{
    fn display_iter(self) -> impl fmt::Display {
        let iter = self.into_iter();
        fmt::from_fn(move |f| {
            for item in iter.clone() {
                fmt::Display::fmt(&item, f)?;
            }
            Ok(())
        })
    }
}

impl<S> Token<S> {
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
pub(crate) fn tokenize_file(source: &str) -> Vec<Token<&str>> {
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
    fn displays_an_iterator_twice_into_a_byte_buffer() {
        use std::io::Write;

        let items = (1..=3).display_iter();
        let mut bytes = [0; 6];
        write!(bytes.as_mut_slice(), "{items}{items}").unwrap();
        assert_eq!(&bytes, b"123123");
    }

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
            assert_eq!(tokens.iter().display_iter().to_string(), source);
        }
    }
}
