use std::collections::HashMap;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::{FieldValue, Meta};

use crate::config::Config;

mod expr;
mod spec;

use expr::format_expr;

pub use spec::format_spec_attribute;

/// The main formatter struct that tracks state during formatting.
pub struct Formatter<'a> {
    /// The output string being built
    output: String,
    /// Configuration settings
    settings: &'a Config,
    /// Map of line numbers to comments/empty lines
    whitespace_and_comments: HashMap<usize, Option<String>>,
    /// Current indentation level (in spaces)
    base_indent: usize,
}

impl<'a> Formatter<'a> {
    /// Create a formatter with comment map and base indentation (for comment-preserving formatting).
    pub fn new(
        settings: &'a Config,
        base_indent: usize,
        whitespace_and_comments: HashMap<usize, Option<String>>,
    ) -> Self {
        Self {
            output: String::new(),
            settings,
            whitespace_and_comments,
            base_indent,
        }
    }

    /// Set the current indentation level.
    pub fn set_indent(&mut self, spaces: usize) {
        self.base_indent = spaces;
    }

    /// Write a string to the output.
    pub fn write(&mut self, s: &str) {
        self.output.push_str(s);
    }

    /// Write a newline to the output.
    pub fn newline(&mut self) {
        self.output.push('\n');
    }

    /// Write indentation spaces.
    pub fn write_indent(&mut self) {
        self.output.push_str(&" ".repeat(self.base_indent));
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
            self.write_indent();
        }

        if field.colon_token.is_none() {
            self.write(&format!("{},", field.member.to_token_stream()));
        } else {
            let value_str = if let syn::Expr::Array(array) = &field.expr {
                let elem_strs = Vec::from_iter(array.elems.iter().map(format_expr));
                let elem_lines: Vec<usize> = array
                    .elems
                    .iter()
                    .map(|e| e.span().start().line.saturating_sub(1))
                    .collect();
                let bracket_line = array
                    .bracket_token
                    .span
                    .open()
                    .start()
                    .line
                    .saturating_sub(1);
                self.format_array(&elem_strs, Some(&elem_lines), Some(bracket_line))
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
    fn reindent_expr_lines(&self, value: String) -> String {
        let mut lines = value.split('\n');
        let Some(first_line) = lines.next() else {
            return String::new();
        };
        let mut result = String::from(first_line);
        for line in lines {
            result.push('\n');
            let indent = line.len() - line.trim_start().len();
            if indent == line.len() {
                // Keep blank lines blank instead of indenting whitespace.
                continue;
            }
            // `prettyplease` indents continuation lines in 4-space steps.
            let (levels, extra) = (indent / 4, indent % 4);
            let new_indent = self.base_indent + levels * self.settings.tab_spaces + extra;
            result.push_str(&" ".repeat(new_indent));
            result.push_str(line.trim_start());
        }
        result
    }

    /// Format an array expression with proper indentation.
    ///
    /// When `elem_lines` is provided, comments from `self.whitespace_and_comments`
    /// are flushed before each element at the appropriate line positions.
    /// `bracket_line` is the 0-indexed line of the opening `[`, used to determine
    /// the comment range for the first element.
    fn format_array(
        &mut self,
        elems: &[String],
        elem_lines: Option<&[usize]>,
        bracket_line: Option<usize>,
    ) -> String {
        if elems.is_empty() {
            return "[]".to_string();
        }

        let mut result = String::from("[\n");
        let elem_indent = " ".repeat(self.base_indent + self.settings.tab_spaces);

        for (i, elem) in elems.iter().enumerate() {
            if let Some(lines) = elem_lines {
                let target_line = lines[i];
                let start_line = if i == 0 {
                    bracket_line.map_or(target_line, |bl| bl + 1)
                } else {
                    lines[i - 1] + 1
                };

                for line_idx in start_line..target_line {
                    if let Some(comment_opt) = self.whitespace_and_comments.remove(&line_idx)
                        && let Some(comment) = comment_opt
                    {
                        result.push_str(&elem_indent);
                        result.push_str("// ");
                        result.push_str(&comment);
                        result.push('\n');
                    }
                }
            }

            result.push_str(&elem_indent);
            result.push_str(elem);
            result.push_str(",\n");
        }

        result.push_str(&" ".repeat(self.base_indent));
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
