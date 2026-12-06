use std::collections::HashMap;

use quote::ToTokens;
use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use syn::spanned::Spanned;
use syn::{ExprArray, FieldValue, Meta};

use crate::config::Config;

mod expr;
mod spec;

use expr::format_expr;

pub use spec::format_spec_payload;

/// The main formatter struct that tracks state during formatting.
pub struct Formatter<'a> {
    /// The output string being built
    output: String,
    /// Configuration settings
    settings: &'a Config,
    /// Standalone comments keyed by source line
    comments: HashMap<usize, &'a str>,
    base_indent: &'a str,
    field_indent: String,
}

impl<'a> Formatter<'a> {
    /// Create a formatter with comment map and base indentation (for comment-preserving formatting).
    pub fn new(
        settings: &'a Config,
        base_indent: &'a str,
        comments: HashMap<usize, &'a str>,
    ) -> Self {
        Self {
            output: String::new(),
            settings,
            comments,
            base_indent,
            field_indent: settings.nested_indent(base_indent),
        }
    }

    /// Write a string to the output.
    pub fn write(&mut self, s: &str) {
        self.output.push_str(s);
    }

    /// Write a newline to the output.
    pub fn newline(&mut self) {
        self.output.push('\n');
    }

    /// Indent a field or its leading comment.
    pub fn write_field_indent(&mut self) {
        self.output.push_str(&self.field_indent);
    }

    /// Get the formatted output.
    pub fn finish(self) -> String {
        self.output
    }

    /// Format a spec field into the output.
    pub fn format_spec_field(&mut self, field: &FieldValue) {
        // Add cfg attribute if present
        if let Some(cfg_attr) = Self::find_cfg_attribute(&field.attrs)
            && let Ok(meta) = cfg_attr.parse_args::<Meta>()
        {
            self.write(&Self::format_cfg_attr(&meta));
            self.newline();
            self.write_field_indent();
        }

        if field.colon_token.is_none() {
            self.write(&format!("{},", field.member.to_token_stream()));
        } else {
            let value_str = if let syn::Expr::Array(array) = &field.expr {
                self.format_array(array)
            } else {
                self.reindent_expr_lines(format_expr(&field.expr))
            };
            self.write(&format!(
                "{}: {},",
                field.member.to_token_stream(),
                value_str
            ));
        }
    }

    /// Re-indent the continuation lines of a multi-line expression value.
    ///
    /// `prettyplease` formats the expression as a standalone top-level item, so
    /// its continuation lines are indented from column 0. Shift them so that
    /// they line up with the spec field instead, mapping each `prettyplease`
    /// indentation level to `tab_spaces` at the field's indentation.
    ///
    /// Continuation lines that begin inside a multi-line string literal are
    /// literal content; shifting them would corrupt the value, so those lines
    /// are kept exactly as `prettyplease` printed them.
    fn reindent_expr_lines(&self, value: String) -> String {
        let literal_lines = literal_content_lines(&value);
        let mut lines = value.split('\n');
        let Some(first_line) = lines.next() else {
            return String::new();
        };
        let mut result = String::from(first_line);
        for (index, line) in lines.enumerate() {
            result.push('\n');
            if literal_lines[index] {
                // The line begins inside a string literal: keep it verbatim.
                result.push_str(line);
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            if indent == line.len() {
                // Keep blank lines blank instead of indenting whitespace.
                continue;
            }
            // `prettyplease` indents continuation lines in 4-space steps.
            let (levels, extra) = (indent / 4, indent % 4);
            let new_indent = self.field_indent.len() + levels * self.settings.tab_spaces + extra;
            result.push_str(&" ".repeat(new_indent));
            result.push_str(line.trim_start());
        }
        result
    }

    /// Format each array element with the standalone comments that precede it.
    fn format_array(&mut self, array: &ExprArray) -> String {
        if array.elems.is_empty() {
            return "[]".to_string();
        }

        let mut result = String::from("[\n");
        let elem_indent = self.settings.nested_indent(&self.field_indent);
        // Spans are one-based. The opening bracket's line number is also
        // the zero-based index of the first possible comment on the next line.
        let mut next_comment_line = array.bracket_token.span.open().start().line;
        for elem in &array.elems {
            let elem_line = elem.span().start().line;
            for line in next_comment_line..elem_line.saturating_sub(1) {
                if let Some(comment) = self.comments.remove(&line) {
                    result.push_str(&elem_indent);
                    write_comment_line(&mut result, comment);
                }
            }
            next_comment_line = elem_line;

            result.push_str(&elem_indent);
            result.push_str(&format_expr(elem));
            result.push_str(",\n");
        }

        result.push_str(&self.field_indent);
        result.push(']');

        result
    }

    /// Find a cfg attribute in the attribute list.
    fn find_cfg_attribute(attrs: &[syn::Attribute]) -> Option<&syn::Attribute> {
        attrs.iter().find(|attr| attr.path().is_ident("cfg"))
    }

    /// Format a cfg attribute.
    fn format_cfg_attr(meta: &Meta) -> String {
        let tokens = quote::quote!(#meta);
        format!("#[cfg({})]", tokens)
    }
}

/// Mark the lines of `value` that begin inside a token spanning multiple
/// lines: a multi-line string literal. Re-indenting such a line would change
/// the literal's content, so callers must keep those lines unchanged.
fn literal_content_lines(value: &str) -> Vec<bool> {
    let mut in_literal = vec![false; value.split('\n').count()];
    let mut line = 0;
    let mut offset = 0;
    for token in tokenize(value, FrontmatterAllowed::No) {
        let len = token.len as usize;
        let text = &value[offset..offset + len];
        offset += len;
        let spans_lines = matches!(
            token.kind,
            TokenKind::Literal { .. } | TokenKind::BlockComment { .. }
        );
        // A newline inside a token continues it on the next line, unless the
        // newline is the token's last byte: the next line then starts with a
        // new token instead of the token's content. When a newline is
        // processed, `line` is the number of newlines already seen, which is
        // the index of the line that follows this one in the result.
        for (index, _) in text.match_indices('\n') {
            if spans_lines && index + 1 < text.len() {
                in_literal[line] = true;
            }
            line += 1;
        }
    }
    in_literal
}

fn write_comment_line(output: &mut String, text: &str) {
    output.push_str("//");
    if !text.is_empty() {
        output.push(' ');
        output.push_str(text);
    }
    output.push('\n');
}
