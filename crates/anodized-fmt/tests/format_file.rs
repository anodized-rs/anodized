use anodized_fmt::{Config, format_file};
use pretty_assertions::assert_eq;

#[track_caller]
fn assert_formats_file(input: &str, expected: &str) {
    assert_formats_file_with_config(input, expected, &Config::default());
}

#[track_caller]
fn assert_formats_file_with_config(input: &str, expected: &str, config: &Config) {
    let formatted = format_file(input, config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, config).unwrap(), formatted);
}

// Attribute discovery

#[test]
fn discovers_specs_on_items_methods_and_loops() {
    assert_formats_file(
        include_str!("fixtures/change/items.in.rs"),
        include_str!("fixtures/change/items.out.rs"),
    );
}

#[test]
fn formats_specs_in_macros_and_skips_lookalikes() {
    assert_formats_file(
        include_str!("fixtures/change/macros.in.rs"),
        include_str!("fixtures/change/macros.out.rs"),
    );
}

#[test]
fn rejects_mismatched_or_unclosed_delimiters() {
    for source in ["#[spec(requires: [x))] fn f() {}", "m!{", "fn f() {}]"] {
        assert!(format_file(source, &Config::default()).is_err(), "{source}");
    }
}

// Source preservation and indentation

#[test]
fn preserves_surrounding_code() {
    let source = include_str!("fixtures/keep/surrounding_code.rs");
    assert_formats_file(source, source);
}

#[test]
fn uses_the_line_indent_when_an_attribute_follows_a_block_comment() {
    assert_formats_file(
        "/* first\n  */   #[spec(// keep\npure)]",
        "/* first\n  */   #[spec(\n      // keep\n      pure,\n  )]",
    );
}

#[test]
fn replaces_only_payload_bytes_and_preserves_indentation() {
    let config = Config {
        hard_tabs: true,
        ..Config::default()
    };
    let source = include_str!("fixtures/keep/payload_bytes.rs");
    assert_formats_file_with_config(source, source, &config);
}

#[test]
fn comments_are_scoped_to_their_spec_payload() {
    assert_formats_file(
        include_str!("fixtures/change/comment_scope.in.rs"),
        include_str!("fixtures/change/comment_scope.out.rs"),
    );
}
