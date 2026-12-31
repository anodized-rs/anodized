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
fn changes_various_items() {
    assert_formats_file(
        include_str!("../fixtures/file/change/various_items.in.rs"),
        include_str!("../fixtures/file/change/various_items.out.rs"),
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
fn keeps_payload_bytes() {
    let source = include_str!("../fixtures/file/keep/payload_bytes.rs");
    assert_formats_file(source, source);
}

#[test]
fn changes_specs_nested_in_cfg_attr() {
    assert_formats_file(
        include_str!("../fixtures/file/change/nested_specs.in.rs"),
        include_str!("../fixtures/file/change/nested_specs.out.rs"),
    );
}

#[test]
fn leaves_non_spec_meta_items_unchanged() {
    let source = include_str!("../fixtures/file/keep/non_spec_meta_items.rs");
    assert_formats_file(source, source);
}
