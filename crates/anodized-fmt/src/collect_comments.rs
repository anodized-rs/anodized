use std::collections::HashMap;

use crop::Rope;
use proc_macro2::LineColumn;

/// Map zero-based source lines to the text following a standalone `//`.
pub(crate) fn extract_standalone_comments(
    source: &str,
    start_line: usize,
) -> HashMap<usize, String> {
    let mut result = HashMap::new();

    for (idx, line) in source.lines().enumerate() {
        if let Some(text) = line.trim_start().strip_prefix("//") {
            result.insert(start_line + idx, text.trim().to_owned());
        }
    }

    result
}

/// Check if source text has block comments, inline comments, or comments
/// inside nested delimiters.
///
/// Comments inside `[]` brackets are allowed — those are handled by the formatter's
/// comment-aware array formatting. Comments inside `{}` or `()` are problematic
/// because prettyplease strips them when reformatting expressions.
pub(crate) fn has_problematic_comments(source: &str) -> bool {
    // A block comment is not represented in syn's tokens. As for inline line
    // comments below, leave the original attribute alone when in doubt.
    if source.contains("/*") {
        return true;
    }
    for line in source.lines() {
        if let Some((before, _after)) = line.split_once("//") {
            let before_trimmed = before.trim();
            if !before_trimmed.is_empty() && !before_trimmed.starts_with("//") {
                return true;
            }
        }
    }

    let mut block_depth: i32 = 0;

    for line in source.lines() {
        let trimmed = line.trim();

        let code_part = trimmed
            .split_once("//")
            .map_or(trimmed, |(before, _)| before);

        for ch in code_part.chars() {
            match ch {
                '{' => block_depth += 1,
                '}' => block_depth = block_depth.saturating_sub(1),
                _ => {}
            }
        }

        if block_depth > 0 && trimmed.starts_with("//") {
            return true;
        }
    }

    false
}

/// Convert a LineColumn position to a byte offset in the Rope.
pub fn line_column_to_byte(source: &Rope, point: LineColumn) -> usize {
    let line_byte = source.byte_of_line(point.line - 1);
    let line = source.line(point.line - 1);
    let char_byte: usize = line.chars().take(point.column).map(|c| c.len_utf8()).sum();
    line_byte + char_byte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_standalone_comments() {
        let source = "requires: x > 0,\n// This is a comment\nensures: *output > 0";
        let comments = extract_standalone_comments(source, 0);

        assert_eq!(
            comments.get(&1).map(String::as_str),
            Some("This is a comment")
        );
        assert!(!comments.contains_key(&0)); // Code line, not a comment
        assert!(!comments.contains_key(&2)); // Code line, not a comment
    }

    #[test]
    fn test_extract_multiple_comments_and_empty_lines() {
        let source = "// First comment\n\n//\nrequires: x > 0";
        let comments = extract_standalone_comments(source, 5);

        assert_eq!(comments.get(&5).map(String::as_str), Some("First comment"));
        assert!(!comments.contains_key(&6));
        assert_eq!(comments.get(&7).map(String::as_str), Some(""));
        assert!(!comments.contains_key(&8)); // Code line
    }

    #[test]
    fn test_has_problematic_comments_inline() {
        let source = "requires: x > 0, // inline comment\nensures: *output > 0";
        assert!(has_problematic_comments(source));
    }

    #[test]
    fn test_has_problematic_comments_in_block() {
        let source = "requires: {\n    // comment in block\n    x > 0\n}";
        assert!(has_problematic_comments(source));
    }

    #[test]
    fn test_has_no_problematic_comments_in_array() {
        let source = "requires: [\n    // comment in array\n    x > 0,\n    y > 0\n]";
        assert!(!has_problematic_comments(source));
    }

    #[test]
    fn test_has_no_problematic_comments_standalone() {
        let source =
            "// standalone comment\nrequires: x > 0,\n// another standalone\nensures: *output > 0";
        assert!(!has_problematic_comments(source));
    }
}
