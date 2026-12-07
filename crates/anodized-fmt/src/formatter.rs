use std::collections::HashMap;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{ExprArray, FieldValue, Meta};

use crate::config::Config;

mod expr;
pub(crate) mod rustfmt;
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
                format_expr(&field.expr)
            };
            self.write(&format!(
                "{}: {},",
                field.member.to_token_stream(),
                value_str
            ));
        }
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

fn write_comment_line(output: &mut String, text: &str) {
    output.push_str("//");
    if !text.is_empty() {
        output.push(' ');
        output.push_str(text);
    }
    output.push('\n');
}
