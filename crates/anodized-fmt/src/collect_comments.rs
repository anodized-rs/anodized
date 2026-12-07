use std::collections::HashMap;

use ra_ap_rustc_lexer::TokenKind;

use crate::lexer::Token;

/// Collect standalone line comments by payload-relative line. Return `None` if
/// the renderer cannot preserve a comment's position or its documentation style.
pub(crate) fn collect_comments(payload: &[Token<'_>]) -> Option<HashMap<usize, String>> {
    let mut comments = HashMap::new();
    let mut line = 0;
    // The opening parenthesis precedes the payload on line zero.
    let mut last_code_line = 0;
    let mut expression_depth = 0;
    for token in payload {
        let start_line = line;
        line += token.text.matches('\n').count();
        match token.kind {
            TokenKind::Whitespace => continue,
            TokenKind::LineComment { doc_style: None }
                if start_line != last_code_line && expression_depth == 0 =>
            {
                comments.insert(start_line, token.text[2..].trim().to_owned());
            }
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => return None,
            // Array elements can carry standalone comments. Parenthesized
            // expressions and blocks are printed by prettyplease.
            TokenKind::OpenParen | TokenKind::OpenBrace => expression_depth += 1,
            TokenKind::CloseParen | TokenKind::CloseBrace => expression_depth -= 1,
            _ => {}
        }
        last_code_line = line;
    }
    Some(comments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_bare_and_standalone_comments_with_their_line_numbers() {
        let source = "\n  // First /* comment\r\n\r\n//\nrequires: [\n  // second\ntrue]";
        let tokens = crate::lexer::tokenize_file(source);
        let comments = collect_comments(&tokens).unwrap();
        assert_eq!(
            comments,
            HashMap::from([
                (1, "First /* comment".to_owned()),
                (3, String::new()),
                (5, "second".to_owned()),
            ])
        );
    }
}
