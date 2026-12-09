macro_rules! fixture {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/",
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
    let tokens = tokenize_file(input);
    let trees = token_trees(&tokens).unwrap();
    let attribute = SpecAttr::from_tokens(&trees).expect("expected a #[spec(...)] fixture");
    format_spec_attribute(config, attribute, "")
}

#[track_caller]
fn assert_formats(input: &str, expected: &str) {
    let config = Config::default();
    let formatted =
        format_attribute(input, &config).expect("expected the attribute to be formatted");
    assert_eq!(
        format_attribute(&formatted, &config).as_deref(),
        Some(formatted.as_str()),
        "formatting the attribute twice changed it"
    );
    pretty_assertions::assert_eq!(formatted, expected);
}
