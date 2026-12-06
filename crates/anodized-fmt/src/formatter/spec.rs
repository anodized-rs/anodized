use std::collections::HashMap;

use anodized_core::syntax::{Keyword, SpecFields};
use syn::spanned::Spanned;

use crate::config::Config;

use super::{Formatter, write_comment_line};

/// Format the payload between the parentheses of a spec attribute.
///
/// This is the main entry point for formatting a spec attribute. It:
/// 1. Creates a formatter with the comment map and base indentation
/// 2. Formats the spec fields
/// 3. Returns the formatted payload if all comments were emitted
pub fn format_spec_payload(
    spec_fields: &SpecFields,
    config: &Config,
    base_indent: &str,
    comments: HashMap<usize, &str>,
) -> Option<String> {
    let mut formatter = Formatter::new(config, base_indent, comments);
    formatter.spec_fields(spec_fields);
    formatter.comments.is_empty().then(|| formatter.finish())
}

impl Formatter<'_> {
    /// Format SpecFields into the output.
    pub fn spec_fields(&mut self, spec_fields: &SpecFields) {
        if let Some(compact) = self.compact_spec(spec_fields) {
            self.write(&compact);
            return;
        }

        if spec_fields.fields.is_empty() {
            return;
        }

        // Use vertical layout
        self.newline();

        let mut next_comment_line = 0;
        for field in &spec_fields.fields {
            let field_line = field.member.span().start().line.saturating_sub(1);
            for line in next_comment_line..field_line {
                if let Some(comment) = self.comments.remove(&line) {
                    self.write_field_indent();
                    write_comment_line(&mut self.output, comment);
                }
            }
            // Span lines are one-based, so this is the next zero-based line.
            next_comment_line = field.expr.span().end().line;

            self.write_field_indent();
            self.format_spec_field(field);
            self.newline();
        }

        self.output.push_str(self.base_indent);
    }

    fn compact_spec(&self, spec_fields: &SpecFields) -> Option<String> {
        if spec_fields.fields.is_empty() || !self.comments.is_empty() {
            return None;
        }

        let fields = &spec_fields.fields;
        if fields.iter().any(|field| !field.attrs.is_empty()) {
            return None;
        }
        if fields.len() > 1
            && !fields.iter().all(|field| {
                field.colon_token.is_none()
                    && matches!(
                        Keyword::from(&field.member),
                        Keyword::Functional
                            | Keyword::Pure
                            | Keyword::Total
                            | Keyword::Deterministic
                            | Keyword::Effectfree
                            | Keyword::Infallible
                            | Keyword::Terminating
                    )
            })
        {
            return None;
        }

        let mut candidate = Formatter::new(self.settings, self.base_indent, HashMap::new());
        for field in fields {
            candidate.format_spec_field(field);
            candidate.write(" ");
        }
        let body = candidate.finish();
        let body = body.strip_suffix(", ")?;
        if body.contains(['\r', '\n']) {
            return None;
        }

        let width = "#[spec()]".len() + body.chars().count();
        let tab_spaces = self.settings.tab_spaces;
        let indent_width = self
            .base_indent
            .bytes()
            .map(|b| if b == b'\t' { tab_spaces } else { 1 })
            .sum();
        let available_width = self.settings.max_width.saturating_sub(indent_width);
        (width <= available_width).then(|| body.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_str;

    #[test]
    fn test_format_simple_spec() {
        let spec_fields: SpecFields = parse_str("requires: x > 0").unwrap();
        let config = Config::default();
        let comments = HashMap::new();

        let formatted = format_spec_payload(&spec_fields, &config, "", comments);

        assert_eq!(formatted.as_deref(), Some("requires: x > 0"));
    }

    #[test]
    fn test_format_empty_spec() {
        let spec_fields: SpecFields = parse_str("").unwrap();
        let config = Config::default();
        let comments = HashMap::new();

        let formatted = format_spec_payload(&spec_fields, &config, "", comments);

        assert_eq!(formatted.as_deref(), Some(""));
    }

    #[test]
    fn test_format_multiline_closure_value_indentation() {
        // `prettyplease` breaks a long closure value across lines, indenting its
        // continuation lines from column 0. The lines must be shifted to line up
        // under the spec field instead, using the configured `tab_spaces`.
        let spec_fields: SpecFields = parse_str(
            "ensures: |r| [value(r) % specs::p() == specs::limbs(&input_limbs, 51) % specs::p(), limbs_lt(r, 52)]",
        )
        .unwrap();
        let config = Config::default();
        let comments = HashMap::new();

        let formatted = format_spec_payload(&spec_fields, &config, "", comments);

        assert_eq!(
            formatted.as_deref(),
            Some(
                "\n    ensures: |r| [\n        value(r) % specs::p() == specs::limbs(&input_limbs, 51) % specs::p(),\n        limbs_lt(r, 52),\n    ],\n"
            )
        );
    }

    #[test]
    fn test_format_multiline_closure_value_honors_tab_spaces() {
        let spec_fields: SpecFields = parse_str(
            "ensures: |r| [value(r) % specs::p() == specs::limbs(&input_limbs, 51) % specs::p(), limbs_lt(r, 52)]",
        )
        .unwrap();
        let config = Config {
            tab_spaces: 2,
            ..Config::default()
        };
        let comments = HashMap::new();

        let formatted = format_spec_payload(&spec_fields, &config, "", comments);

        assert_eq!(
            formatted.as_deref(),
            Some(
                "\n  ensures: |r| [\n    value(r) % specs::p() == specs::limbs(&input_limbs, 51) % specs::p(),\n    limbs_lt(r, 52),\n  ],\n"
            )
        );
    }
}
