use anodized_core::syntax::SpecFields;

use crate::{
    Config, FormatError, collect::collect_spec_attrs_in_file, collect_comments::collect_comments,
    formatter::format_spec_payload,
};

/// Format spec payloads and copy the surrounding source verbatim.
pub fn format_file(source: &str, config: &Config) -> Result<String, FormatError> {
    let mut output = String::with_capacity(source.len());
    let mut copied = 0;
    for attr in collect_spec_attrs_in_file(source)? {
        let payload = &source[attr.payload.clone()];
        let Some(comments) = collect_comments(payload) else {
            continue;
        };
        let Ok(fields) = syn::parse_str::<SpecFields>(payload) else {
            continue;
        };
        if let Some(formatted) = format_spec_payload(&fields, config, attr.base_indent, comments) {
            output.push_str(&source[copied..attr.payload.start]);
            output.push_str(&formatted);
            copied = attr.payload.end;
        }
    }
    output.push_str(&source[copied..]);
    Ok(output)
}

/// Check if a file's spec attributes are formatted according to the config.
pub fn check_file(source: &str, config: &Config) -> Result<bool, FormatError> {
    Ok(format_file(source, config)? == source)
}
