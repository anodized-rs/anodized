use std::ops::Range;

use crop::Rope;
use syn::{parse_file, spanned::Spanned};

use crate::{
    FormatError,
    collect::{SpecAttr, collect_spec_attrs_in_file},
    collect_comments::line_column_to_byte,
    config::Config,
    formatter::format_spec_attribute,
};

use anodized_core::syntax::SpecFields;

#[derive(Debug)]
struct TextEdit {
    range: Range<usize>,
    new_text: String,
}

/// Format all #[spec] attributes in a Rust source file.
///
/// This is the main entry point for the formatter. It:
/// 1. Parses the source file with syn
/// 2. Collects all #[spec] attributes using a visitor
/// 3. For each attribute:
///    - Extracts comments from the token stream
///    - Formats with comment preservation
///    - Tracks the text replacement
/// 4. Applies all replacements to produce formatted output
pub fn format_file(source: &str, config: &Config) -> Result<String, FormatError> {
    let ast = parse_file(source)?;
    let rope = Rope::from(source);
    let spec_attrs = collect_spec_attrs_in_file(&ast, &rope);
    format_source(rope, spec_attrs, config)
}

fn format_source(
    mut source: Rope,
    spec_attrs: Vec<SpecAttr<'_>>,
    config: &Config,
) -> Result<String, FormatError> {
    let mut edits = Vec::new();

    for spec_attr in spec_attrs {
        let attr = spec_attr.attr;
        let span = attr.span();
        let start = span.start();
        let end = span.end();

        // Parse the spec fields.
        let spec_fields = match attr.parse_args::<SpecFields>() {
            Ok(fields) => fields,
            Err(_) => continue, // Skip malformed specs
        };

        // Extract the attribute source text to check for problematic comments
        let start_byte = line_column_to_byte(&source, start);
        let end_byte = line_column_to_byte(&source, end);
        let attr_source = source.byte_slice(start_byte..end_byte).to_string();

        // Skip formatting if there are inline comments or comments in nested structures
        // These would be lost during prettyplease/quote formatting
        if crate::collect_comments::has_problematic_comments(&attr_source) {
            continue;
        }

        // Extract standalone comments from the attribute source
        let comments =
            crate::collect_comments::extract_standalone_comments(&attr_source, start.line - 1);

        // Format with comments
        if let Some(formatted) =
            format_spec_attribute(&spec_fields, config, &spec_attr.base_indent, comments)
        {
            edits.push(TextEdit {
                range: start_byte..end_byte,
                new_text: formatted,
            });
        }
    }

    // Apply all edits with offset tracking
    let mut last_offset: isize = 0;
    for edit in edits {
        let start = edit.range.start;
        let end = edit.range.end;
        let new_text = edit.new_text;

        source.replace(
            (start as isize + last_offset) as usize..(end as isize + last_offset) as usize,
            &new_text,
        );
        last_offset += new_text.len() as isize - (end as isize - start as isize);
    }

    Ok(source.to_string())
}

/// Check if a file's #[spec] attributes are formatted correctly
///
/// Returns true if the file is already formatted according to the config
pub fn check_file(source: &str, config: &Config) -> Result<bool, FormatError> {
    let formatted = format_file(source, config)?;
    Ok(formatted == source)
}
