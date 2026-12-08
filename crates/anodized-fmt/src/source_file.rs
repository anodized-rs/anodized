use crate::{
    Config, FormatError, collect::collect_spec_attrs, formatter::rustfmt::format_spec_attribute,
    lexer::tokenize_file, token_tree::token_trees,
};

/// Format spec attributes and copy the surrounding source verbatim.
pub fn format_file(source: &str, config: &Config) -> Result<String, FormatError> {
    let mut output = String::with_capacity(source.len());
    let mut copied = 0;
    let tokens = tokenize_file(source);
    let trees = token_trees(&tokens)?;
    for attr in collect_spec_attrs(&trees) {
        let base_indent = line_indent(&source[..attr.range.start]);
        if let Some(formatted) = format_spec_attribute(config, attr.spec, base_indent) {
            output.push_str(&source[copied..attr.range.start]);
            output.push_str(&formatted);
            copied = attr.range.end;
        }
    }
    output.push_str(&source[copied..]);
    Ok(output)
}

fn line_indent(prefix: &str) -> &str {
    let prefix = prefix.strip_prefix('\u{feff}').unwrap_or(prefix);
    let line = prefix.rsplit(['\r', '\n']).next().unwrap_or_default();
    &line[..line.find(|c| c != ' ' && c != '\t').unwrap_or(line.len())]
}

/// Check if a file's spec attributes are formatted according to the config.
pub fn check_file(source: &str, config: &Config) -> Result<bool, FormatError> {
    Ok(format_file(source, config)? == source)
}
