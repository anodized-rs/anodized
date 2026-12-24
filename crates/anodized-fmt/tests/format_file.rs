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
fn preserves_crlf_line_endings_without_altering_raw_strings() {
    assert_formats_file(
        "#[spec(requires:[true,false])]\r\nfn f() {}\r\n",
        "#[spec(\r\n    requires: [\r\n        true,\r\n        false,\r\n    ],\r\n)]\r\nfn f() {}\r\n",
    );

    // Line comments and blank lines inside a CRLF file also stay CRLF without `\r\r\n`,
    // while newlines inside raw string literals remain verbatim.
    assert_formats_file(
        "#[spec(// keep\r\nrequires:[r\"a\nb\"!=\"\",true])]\r\nfn g() {}\r\n",
        "#[spec(\r\n    // keep\r\n    requires: [\r\n        r\"a\nb\" != \"\",\r\n        true,\r\n    ],\r\n)]\r\nfn g() {}\r\n",
    );

    // A CRLF inside a raw string does not make an LF file switch to CRLF.
    assert_formats_file(
        "const S: &str = r\"a\r\nb\";\n#[spec(requires:[true,false])]\nfn h() {}\n",
        "const S: &str = r\"a\r\nb\";\n#[spec(\n    requires: [\n        true,\n        false,\n    ],\n)]\nfn h() {}\n",
    );
}
