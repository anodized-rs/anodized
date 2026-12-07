use crate::{
    Config, FormatError,
    collect::collect_spec_attrs,
    formatter::rustfmt::{SpecAttrTokens, format_spec_attribute},
    lexer::tokenize_file,
};

/// Format spec attributes and copy the surrounding source verbatim.
pub fn format_file(source: &str, config: &Config) -> Result<String, FormatError> {
    let mut output = String::with_capacity(source.len());
    let mut copied = 0;
    let tokens = tokenize_file(source);
    for attr in collect_spec_attrs(&tokens)? {
        if let Some(spec) = SpecAttrTokens::from_tokens(attr.tokens)
            && let Some(formatted) = format_spec_attribute(config, spec)
        {
            output.push_str(&source[copied..attr.range.start]);
            output.push_str(&formatted);
            copied = attr.range.end;
        }
    }
    output.push_str(&source[copied..]);
    Ok(output)
}

/// Check if a file's spec attributes are formatted according to the config.
pub fn check_file(source: &str, config: &Config) -> Result<bool, FormatError> {
    Ok(format_file(source, config)? == source)
}
