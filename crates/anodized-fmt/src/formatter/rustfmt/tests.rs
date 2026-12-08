use indoc::indoc;

use super::{SpecAttrTokens, format_spec_attribute};
use crate::{Config, lexer::tokenize_file, token_tree::token_trees};

fn format_attribute(input: &str, config: &Config) -> Option<String> {
    let tokens = tokenize_file(input);
    let trees = token_trees(&tokens).unwrap();
    let attribute = SpecAttrTokens::from_tokens(&trees).expect("expected a #[spec(...)] fixture");
    format_spec_attribute(config, attribute, "")
}

#[test]
fn keeps_a_single_qualifier_compact() {
    let input = "#[spec(pure)]";
    assert_eq!(
        format_attribute(input, &Config::default()).as_deref(),
        Some(input)
    );
}

#[test]
fn preserves_comments_around_fields() {
    let input = "#[spec(/* comment 1 */ pure /* comment 2 */ )]";
    let expected = "#[spec(/* comment 1 */ pure /* comment 2 */)]";
    assert_eq!(
        format_attribute(input, &Config::default()).as_deref(),
        Some(expected)
    );
}

#[test]
fn preserves_comments_in_attr_syntax_forgiving_positions() {
    let input = "#[ /*2*/ spec(pure) /*4*/ ]";
    let expected = "#[/*2*/spec(pure)/*4*/]";
    assert_eq!(
        format_attribute(input, &Config::default()).as_deref(),
        Some(expected)
    );
}

#[test]
fn skips_comments_after_hash_or_spec() {
    for input in [
        "# /* comment */ [spec(pure)]",
        "# // comment\n[spec(pure)]",
        "#[spec /* comment */ (pure)]",
        "#[spec // comment\n(pure)]",
    ] {
        assert_eq!(format_attribute(input, &Config::default()), None, "{input}");
    }
}

#[test]
fn accepts_whitespace_after_hash_and_spec() {
    let input = "# \t[spec\n(pure)]";
    assert_eq!(
        format_attribute(input, &Config::default()).as_deref(),
        Some("#[spec(pure)]")
    );
}

#[test]
fn formats_a_simple_precondition() {
    let input = "#[spec(requires:x>0)]";
    let expected = "#[spec(requires: x > 0)]";
    assert_eq!(
        format_attribute(input, &Config::default()).as_deref(),
        Some(expected)
    );
}

#[test]
fn wraps_fields_that_exceed_the_configured_width() {
    let config = Config {
        max_width: 40,
        ..Config::default()
    };
    let input = "#[spec(requires:balance>=amount,ensures:remaining>=0)]";
    let expected = indoc! {"
        #[spec(
            requires: balance >= amount,
            ensures: remaining >= 0,
        )]"};
    assert_eq!(format_attribute(input, &config).as_deref(), Some(expected));
}

#[test]
fn removes_one_hard_tab_and_preserves_multiline_literal_contents() {
    let config = Config {
        hard_tabs: true,
        ..Config::default()
    };
    let input = "#[spec(requires: r\"first\n\tsecond\".is_empty(), pure)]";
    let expected = indoc! {"
        #[spec(
        \trequires: r\"first
        \tsecond\"
        \t\t.is_empty(),
        \tpure,
        )]"};
    assert_eq!(format_attribute(input, &config).as_deref(), Some(expected));
}
