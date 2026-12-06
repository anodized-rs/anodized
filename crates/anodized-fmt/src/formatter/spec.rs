use std::collections::HashMap;

use anodized_core::syntax::SpecFields;
use syn::spanned::Spanned;

use crate::{collect::ParentIndent, config::Config};

use super::Formatter;

/// Format a complete #[spec(...)] attribute with comment preservation.
///
/// This is the main entry point for formatting a spec attribute. It:
/// 1. Creates a formatter with the comment map and base indentation
/// 2. Formats the spec fields
/// 3. Returns the complete #[spec(...)] string
pub fn format_spec_attribute(
    spec_fields: &SpecFields,
    config: &Config,
    base_indent: &ParentIndent,
    comments: HashMap<usize, Option<String>>,
) -> String {
    let indent_spaces = base_indent.total_spaces(config.tab_spaces);
    let mut formatter = Formatter::new(config, indent_spaces, comments);
    formatter.spec_fields(spec_fields);
    formatter.finish()
}

impl Formatter<'_> {
    /// Format SpecFields into the output.
    pub fn spec_fields(&mut self, spec_fields: &SpecFields) {
        if let Some(compact) = self.compact_spec(spec_fields) {
            self.write(&compact);
            return;
        }

        let base_indent = self.base_indent;
        self.write("#[spec(");

        if spec_fields.fields.is_empty() {
            self.write(")]");
            return;
        }

        // Use vertical layout
        self.newline();
        let field_indent = base_indent + self.settings.tab_spaces;
        self.set_indent(field_indent);

        let mut next_comment_line = 0;
        for field in &spec_fields.fields {
            let field_line = field.member.span().start().line.saturating_sub(1);
            for line in next_comment_line..field_line {
                if let Some(Some(comment)) = self.whitespace_and_comments.remove(&line) {
                    self.write_indent();
                    self.write("// ");
                    self.write(&comment);
                    self.newline();
                }
            }
            // Span lines are one-based, so this is the next zero-based line.
            next_comment_line = field.expr.span().end().line;

            self.write_indent();
            self.format_spec_field(field);
            self.newline();
        }

        // Return to base indentation for closing bracket
        self.set_indent(base_indent);
        self.write_indent();
        self.write(")]");
    }

    fn compact_spec(&self, spec_fields: &SpecFields) -> Option<String> {
        if spec_fields.fields.is_empty() || !self.whitespace_and_comments.is_empty() {
            return None;
        }

        let mut fields: Vec<_> = spec_fields.fields.iter().collect();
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

        if self.settings.reorder_spec_items {
            fields.sort_by_key(|field| Keyword::from(&field.member));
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

        let attribute = format!("#[spec({body})]");
        let available_width = self.settings.max_width.saturating_sub(self.base_indent);
        (attribute.chars().count() <= available_width).then_some(attribute)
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
        let indent = ParentIndent::default();

        let formatted = format_spec_attribute(&spec_fields, &config, &indent, comments);

        assert_eq!(formatted, "#[spec(requires: x > 0)]");
    }

    #[test]
    fn test_format_empty_spec() {
        let spec_fields: SpecFields = parse_str("").unwrap();
        let config = Config::default();
        let comments = HashMap::new();
        let indent = ParentIndent::default();

        let formatted = format_spec_attribute(&spec_fields, &config, &indent, comments);

        assert_eq!(formatted, "#[spec()]");
    }
}
