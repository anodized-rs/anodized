use anodized_fmt::{Config, format_file};
use pretty_assertions::assert_eq;

#[track_caller]
fn assert_formats_file(input: &str, expected: &str) {
    let config = Config::default();
    let formatted = format_file(input, &config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn discovers_nested_spec_attributes_and_skips_lookalikes() {
    assert_formats_file(
        include_str!("fixtures/change/discovery.in.rs"),
        include_str!("fixtures/change/discovery.out.rs"),
    );
}

#[test]
fn rejects_mismatched_or_unclosed_delimiters() {
    for source in ["#[spec(requires: [x))] fn f() {}", "m!{", "fn f() {}]"] {
        assert!(format_file(source, &Config::default()).is_err(), "{source}");
    }
}

#[test]
fn uses_the_line_indent_when_an_attribute_follows_a_block_comment() {
    assert_formats_file(
        "/* first\n  */   #[spec(// keep\npure)]",
        "/* first\n  */   #[spec(\n      // keep\n      pure,\n  )]",
    );
}

#[test]
fn preserves_bom_crlf_and_unicode() {
    let source = include_str!("fixtures/keep/payload_bytes.rs");
    assert_formats_file(source, source);
}
