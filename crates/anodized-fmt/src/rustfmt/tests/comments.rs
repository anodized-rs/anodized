use super::{assert_formats, format_attribute};
use crate::Config;
use indoc::indoc;

#[test]
fn preserves_comments_around_fields() {
    let input = "#[spec(/* comment 1 */ pure /* comment 2 */ )]";
    let expected = "#[spec(/* comment 1 */ pure /* comment 2 */)]";
    assert_formats(input, expected);
}

#[test]
fn preserves_comments_in_attr_syntax_forgiving_positions() {
    let input = "#[ /*2*/ spec(pure) /*4*/ ]";
    let expected = "#[/*2*/spec(pure)/*4*/]";
    assert_formats(input, expected);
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
fn preserves_comments_after_spec_when_decoding() {
    for (input, expected) in [
        ("#[ spec /* keep */ (pure)]", "#[spec/* keep */(pure)]"),
        ("#[ spec // keep\n(pure)]", "#[spec// keep\n(pure)]"),
        (
            "#[ spec /* first */  /* second */ (pure)]",
            "#[spec/* first */  /* second */(pure)]",
        ),
    ] {
        assert_eq!(
            format_attribute(input, &Config::default()).as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn accepts_whitespace_after_hash_and_spec() {
    let input = "# \t[spec\n(pure)]";
    assert_formats(input, "#[spec(pure)]");
}

#[test]
fn keeps_comments_inside_a_block_expression() {
    let input = indoc! {"
        #[spec(
            requires: {
                // Just a longer way of writing `true` :)
                let x = a;
                x > 0
            },
                    // Result is positive
            ensures: *output > 0,
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: {
                // Just a longer way of writing `true` :)
                let x = a;
                x > 0
            },
            // Result is positive
            ensures: *output > 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn aligns_trailing_field_comments() {
    let input = indoc! {"
        #[spec(
                  // Requires must be positive
            requires: x > 0,      // Inline comment for requires
            ensures: *output > 0,     // Inline comment for ensures
        )]"};
    let expected = indoc! {"
        #[spec(
            // Requires must be positive
            requires: x > 0,      // Inline comment for requires
            ensures: *output > 0, // Inline comment for ensures
        )]"};
    assert_formats(input, expected);
}

#[test]
fn keeps_a_leading_field_comment() {
    let input = indoc! {"
        #[spec(
            // Explain why this is necessary.
            requires: x > 0,
        )]"};
    assert_formats(input, input);
}

#[test]
fn skips_a_verbatim_expression_with_a_trailing_line_comment() {
    let input = indoc! {"
        #[spec(requires: x > 0, // Keep this comment.
        )]"};
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn skips_a_verbatim_expression_with_an_inline_block_comment() {
    let input = "#[spec(requires: /* Explain the threshold. */ x > 0)]";
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn formats_blank_lines_and_bare_comments() {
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
        assert_formats(input, expected);
    }
}

#[test]
fn comment_markers_in_literals_are_formatted_as_code() {
    for expr in [
        r#"s.starts_with("/*")"#,
        r##"s.starts_with(r#"https://example.org"#)"##,
        r#"s.as_bytes().starts_with(b"/* , */")"#,
    ] {
        let input = format!("#[spec(requires:{expr})]");
        let expected = format!("#[spec(requires: {expr})]");
        assert_formats(&input, &expected);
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
            indoc! {"
                #[spec(
                    // inline after the opening parenthesis
                    requires: true,
                )]"},
        ),
        (
            "#[spec(requires:{ let s = \"}\";\n// inside the block\ns.is_empty() })]",
            indoc! {"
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
            indoc! {"
                #[spec(
                    requires: check(
                        // inside the call
                        true,
                    ),
                )]"},
        ),
        (
            "#[spec(\n/// Field documentation\nrequires:true)]",
            indoc! {"
                #[spec(
                    /// Field documentation
                    requires: true,
                )]"},
        ),
    ] {
        assert_formats(input, expected);
    }
}

#[test]
fn preserves_a_multiline_literal_and_the_comment_after_it() {
    let input = r##"#[spec(requires:s.starts_with(r#"{
// literal text
/*"#),
// Explain /* in the prefix
ensures:true)]"##;
    let expected = r##"#[spec(
    requires: s.starts_with(
        r#"{
// literal text
/*"#,
    ),
    // Explain /* in the prefix
    ensures: true,
)]"##;
    assert_formats(input, expected);
}
