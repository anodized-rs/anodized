use anodized_fmt::{Config, format_file};
use pretty_assertions::assert_eq;

#[test]
fn test_format_simple_function() {
    let input = include_str!("fixtures/input/simple_function.rs");
    let expected = include_str!("fixtures/expected/simple_function.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_complex_spec() {
    let input = include_str!("fixtures/input/complex_spec.rs");
    let expected = include_str!("fixtures/expected/complex_spec.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_matches_and_functions() {
    let input = include_str!("fixtures/input/matches_and_functions.rs");
    let expected = include_str!("fixtures/expected/matches_and_functions.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_basic_traits() {
    let input = include_str!("fixtures/input/basic_traits.rs");
    let expected = include_str!("fixtures/expected/basic_traits.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_binds() {
    let input = include_str!("fixtures/input/with_binds.rs");
    let expected = include_str!("fixtures/expected/with_binds.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_capture_patterns() {
    let input = include_str!("fixtures/input/capture_patterns.rs");
    let expected = include_str!("fixtures/expected/capture_patterns.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_with_comments() {
    let input = include_str!("fixtures/input/with_comments.rs");
    let expected = include_str!("fixtures/expected/with_comments.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_array_comments() {
    let input = include_str!("fixtures/input/array_comments.rs");
    let expected = include_str!("fixtures/expected/array_comments.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn preserve_single_item_array() {
    let input = "#[spec(requires: [\n// positive\nx > 0])]\nfn f(x: i32) {}";
    let expected = "#[spec(
    requires: [
        // positive
        x > 0,
    ],
)]
fn f(x: i32) {}";
    assert_eq!(format_file(input, &Config::default()).unwrap(), expected);
}

#[test]
fn test_format_block_and_inline_comments() {
    let input = include_str!("fixtures/input/block_and_inline_comments.rs");
    let expected = include_str!("fixtures/expected/block_and_inline_comments.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_is_idempotent() {
    let inputs = [
        include_str!("fixtures/input/simple_function.rs"),
        include_str!("fixtures/input/array_comments.rs"),
        include_str!("fixtures/input/with_comments.rs"),
    ];
    let config = Config::default();
    for input in inputs {
        let formatted1 = format_file(input, &config).expect("Failed to format first time");
        let formatted2 = format_file(&formatted1, &config).expect("Failed to format second time");
        assert_eq!(formatted1, formatted2, "Formatting should be idempotent");
    }
}

#[test]
fn test_format_preserves_other_code() {
    let input = r#"
        // Some comment
        use anodized::spec;

        const VALUE: i32 = 42;

        #[spec(requires: x > 0)]
        fn foo(x: i32) -> i32 {
            x + VALUE
        }

        #[derive(Debug)]
        struct MyStruct {
            field: i32,
        }
        "#;

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    // Check that other code is preserved
    assert!(formatted.contains("// Some comment"));
    assert!(formatted.contains("const VALUE: i32 = 42;"));
    assert!(formatted.contains("#[derive(Debug)]"));
    assert!(formatted.contains("struct MyStruct"));
}

#[test]
fn test_compact_single_field_and_qualifier_only_specs() {
    let input = "\
#[spec(
    requires: x > 0,
)]
fn f(x: u8) { }
#[spec(ensures: |output| output == 1)]
fn g() -> u8 { 1 }
#[spec(
    infallible,
    deterministic,
)]
fn h() { }\n";
    let expected = "\
#[spec(requires: x > 0)]
fn f(x: u8) { }
#[spec(ensures: |output| output == 1)]
fn g() -> u8 { 1 }
#[spec(infallible, deterministic)]
fn h() { }\n";
    let config = Config::default();
    let formatted = format_file(input, &config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn test_blank_lines_and_bare_comments() {
    let config = Config::default();
    let cases = [
        (
            "#[spec(\n \t\nrequires: true,\n)]",
            "#[spec(requires: true)]",
        ),
        (
            "#[spec(\n//\nrequires:true,\n)]",
            "#[spec(\n    //\n    requires: true,\n)]",
        ),
        (
            "#[spec(requires: [\n//\ntrue])]",
            "#[spec(\n    requires: [\n        //\n        true,\n    ],\n)]",
        ),
        (
            "#[spec(\n    requires: true,\n    //\n)]",
            "#[spec(\n    requires: true,\n    //\n)]",
        ),
    ];
    for (input, expected) in cases {
        let input = format!("{input}\nfn f() {{}}\n");
        let expected = format!("{expected}\nfn f() {{}}\n");
        let formatted = format_file(&input, &config).unwrap();
        assert_eq!(formatted, expected);
        assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
    }
}

#[test]
fn test_compact_spec_respects_width_including_indent() {
    for (indent, hard_tabs) in [("    ", false), ("\t", true)] {
        let input = format!(
            "mod demo {{\n{indent}#[spec(requires: x > 0)]\n{indent}fn f(x: u8) {{}}\n}}\n"
        );
        let mut config = Config {
            max_width: "    #[spec(requires: x > 0)]".len(),
            hard_tabs,
            ..Config::default()
        };
        assert_eq!(format_file(&input, &config).unwrap(), input);

        config.max_width -= 1;
        let formatted = format_file(&input, &config).unwrap();
        assert!(formatted.contains(&format!(
            "{indent}#[spec(\n{indent}{indent}requires: x > 0,\n{indent})]"
        )));
        assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
    }
}

#[test]
fn indents_a_nested_attribute_and_preserves_its_multiline_literal() {
    let input = indoc::indoc! {r#"
        mod demo {
            #[spec(requires:r"first
              second".is_empty(), pure)]
            fn f() {}
        }
    "#};
    let expected = indoc::indoc! {r#"
        mod demo {
            #[spec(
                requires: r"first
              second"
                    .is_empty(),
                pure,
            )]
            fn f() {}
        }
    "#};
    let config = Config::default();
    let formatted = format_file(input, &config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn test_comments_and_conditional_fields_prevent_compaction() {
    let input = "\
#[spec(
    // Explain why this is necessary.
    requires: x > 0,
)]
fn f(x: u8) {}
#[spec(
    #[cfg(unix)]
    requires: x > 0,
)]
fn g(x: u8) {}
#[spec(requires: x > 0, // Keep this comment.
)]
fn h(x: u8) {}
#[spec(requires: /* Explain the threshold. */ x > 0)]
fn i(x: u8) {}\n";
    assert_eq!(format_file(input, &Config::default()).unwrap(), input);
}

#[test]
fn discovers_specs_on_items_methods_and_loops() {
    let source = r#"#[spec(maintains:true)] struct S;
#[spec(maintains:true)] enum E {}
#[spec] trait T { #[spec(maintains:true)] fn f(); }
impl T for S { #[spec(maintains:true)] fn f() {} }
unsafe extern "C" { #[spec(maintains:true)] fn external(); }
#[spec(maintains:true)] fn f() {
    #[spec(maintains:true)] loop { break; }
    if !{ #[spec(maintains:true)] fn inner() {} false } {}
}
"#;
    assert_eq!(
        format_file(source, &Config::default()).unwrap(),
        source.replace("maintains:true", "maintains: true")
    );
}

#[test]
fn formats_specs_in_macros_and_skips_lookalikes() {
    let source = r##"#!/usr/bin/env script #[spec(pure ,total)]
#![other(#[spec(requires:true)])]
// #[spec(pure ,total)]
/* /* nested */ #[spec(pure ,total)] */
const S: &str = "#[spec(pure ,total)]";
const B: &[u8] = br#"#[spec(pure ,total)]"#;
macro_rules! m { () => { #[spec(requires:true)] fn generated() {} }; }
macro newer() { #[spec(requires:true)] fn generated() {} }
mod demo {
    m! { nested!([#[spec(requires:true)]]) }
    path::m!(#[spec(requires:true)]);
    m![#[spec(requires:true)]];
}
#[other(#[spec(requires:true)])]
#[other::spec(pure ,total)]
#[spec]
#[spec(malformed: )]
#[spec(requires:true)]
fn f() {}
"##;
    assert_eq!(
        format_file(source, &Config::default()).unwrap(),
        source.replace("requires:true", "requires: true")
    );
}

#[test]
fn replaces_only_payload_bytes_and_preserves_indentation() {
    let input = "\u{feff}// 日本語\r\n\t# /*a*/ [ spec /*b*/ (requires:call([(\"字)]\", {1})]),pure) /*c*/ ]\r\n\tfn f() {}\r\n";
    let config = Config {
        hard_tabs: true,
        ..Config::default()
    };
    let expected = input.replace(
        "requires:call([(\"字)]\", {1})]),pure",
        "\n\t\trequires: call([(\"字)]\", { 1 })]),\n\t\tpure,\n\t",
    );
    let formatted = format_file(input, &config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn rejects_mismatched_or_unclosed_delimiters() {
    for source in ["#[spec(requires: [x))] fn f() {}", "m!{", "fn f() {}]"] {
        assert!(format_file(source, &Config::default()).is_err(), "{source}");
    }
}

#[test]
fn comment_markers_in_literals_are_formatted_as_code() {
    for expr in [
        r#"s.starts_with("/*")"#,
        r##"s.starts_with(r#"https://example.org"#)"##,
        r#"s.as_bytes().starts_with(b"/* , */")"#,
    ] {
        let input = format!("#[spec(requires:{expr})]\nfn f(s: &str) {{}}");
        let expected = format!("#[spec(requires: {expr})]\nfn f(s: &str) {{}}");
        assert_eq!(format_file(&input, &Config::default()).unwrap(), expected);
    }
}

#[test]
fn preserves_comments_while_formatting_the_payload() {
    for (input, expected) in [
        (
            "#[spec(requires:s.starts_with(\"/*\") /* a /* nested */ comment */)]",
            "#[spec(requires: s.starts_with(\"/*\") /* a /* nested */ comment */)]",
        ),
        (
            "#[spec(// inline after the opening parenthesis\nrequires:true)]",
            indoc::indoc! {"
                #[spec(
                    // inline after the opening parenthesis
                    requires: true,
                )]"},
        ),
        (
            "#[spec(requires:{ let s = \"}\";\n// inside the block\ns.is_empty() })]",
            indoc::indoc! {"
                #[spec(
                    requires: {
                        let s = \"}\";
                        // inside the block
                        s.is_empty()
                    },
                )]"},
        ),
        (
            "#[spec(requires:check(\n// inside the call\ntrue))]",
            indoc::indoc! {"
                #[spec(
                    requires: check(
                        // inside the call
                        true,
                    ),
                )]"},
        ),
        (
            "#[spec(\n/// Field documentation\nrequires:true)]",
            indoc::indoc! {"
                #[spec(
                    /// Field documentation
                    requires: true,
                )]"},
        ),
    ] {
        assert_eq!(format_file(input, &Config::default()).unwrap(), expected);
    }
}

#[test]
fn preserves_a_multiline_literal_and_the_comment_after_it() {
    let input = r##"#[spec(requires:s.starts_with(r#"{
// literal text
/*"#),
// Explain /* in the prefix
ensures:true)]
fn f(s: &str) {}"##;
    let expected = r##"#[spec(
    requires: s.starts_with(
        r#"{
// literal text
/*"#,
    ),
    // Explain /* in the prefix
    ensures: true,
)]
fn f(s: &str) {}"##;
    assert_eq!(format_file(input, &Config::default()).unwrap(), expected);
    assert_eq!(format_file(expected, &Config::default()).unwrap(), expected);
}

#[test]
fn comments_are_scoped_to_their_spec_payload() {
    let source = r#"#[spec(requires:true /* first attribute */)]
fn first() {}
#[spec(
 // Matches "//".
requires:s == "//") /* outside the payload */]
fn second(s: &str) {}
"#;
    let expected = r#"#[spec(requires: true /* first attribute */)]
fn first() {}
#[spec(
    // Matches "//".
    requires: s == "//",
)/* outside the payload */]
fn second(s: &str) {}
"#;
    assert_eq!(format_file(source, &Config::default()).unwrap(), expected);
}
