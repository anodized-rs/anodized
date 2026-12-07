use std::collections::HashMap;

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind};

use crate::lexer::lex;

/// Collect standalone line comments by payload-relative line. Return `None` if
/// the renderer cannot preserve a comment's position or its documentation style.
pub(crate) fn collect_comments(payload: &str) -> Option<HashMap<usize, String>> {
    let mut comments = HashMap::new();
    let mut line = 0;
    // The opening parenthesis precedes the payload on line zero.
    let mut last_code_line = 0;
    let mut nested = 0;
    for (kind, text) in lex(payload, FrontmatterAllowed::No) {
        let start_line = line;
        line += text.bytes().filter(|&b| b == b'\n').count();
        match kind {
            TokenKind::Whitespace => continue,
            TokenKind::LineComment { doc_style: None }
                if start_line != last_code_line && nested == 0 =>
            {
                comments.insert(start_line, text[2..].trim().to_owned());
            }
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => return None,
            // Array elements can carry standalone comments. Parenthesized
            // expressions and blocks are printed by prettyplease.
            TokenKind::OpenParen | TokenKind::OpenBrace => nested += 1,
            TokenKind::CloseParen | TokenKind::CloseBrace => nested -= 1,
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
        let comments = collect_comments(source).unwrap();
        assert_eq!(
            comments,
            HashMap::from([
                (1, "First /* comment".to_owned()),
                (3, String::new()),
                (5, "second".to_owned()),
            ])
        );
    }

    #[test]
    fn counts_lines_inside_literals_without_collecting_their_contents() {
        let source = "requires: r#\"{\n// in literal\n/*\"#,\n// real\nensures: true";
        assert_eq!(
            collect_comments(source).unwrap(),
            HashMap::from([(3, "real".to_owned())])
        );
    }
}
