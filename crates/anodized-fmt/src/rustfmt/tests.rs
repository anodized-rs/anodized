macro_rules! fixture {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/attr/",
            $file
        ))
        .trim()
    };
}

mod comments;
mod layout;
mod lists;

use super::{SpecAttr, format_spec_attribute};
use crate::{Config, lexer::tokenize_file, token_tree::token_trees};

fn format_attribute(input: &str, config: &Config) -> Option<String> {
    format_attribute_with_indent(input, config, "")
}

fn format_attribute_with_indent(input: &str, config: &Config, base_indent: &str) -> Option<String> {
    let tokens = tokenize_file(input);
    let trees = token_trees(&tokens).unwrap();
    let attribute = SpecAttr::from_tokens(&trees).expect("expected a #[spec(...)] fixture");
    format_spec_attribute(config, attribute, base_indent)
}

#[track_caller]
fn assert_formats(input: &str, expected: &str) {
    assert_formats_with_config(input, expected, &Config::default(), "");
}

#[track_caller]
fn assert_formats_with_config(input: &str, expected: &str, config: &Config, base_indent: &str) {
    let formatted = format_attribute_with_indent(input, config, base_indent)
        .expect("expected the attribute to be formatted");
    assert_eq!(
        format_attribute_with_indent(&formatted, config, base_indent).as_deref(),
        Some(formatted.as_str()),
        "formatting the attribute twice changed it"
    );
    pretty_assertions::assert_eq!(formatted, expected);
}
