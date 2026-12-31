use super::test_util::{assert_formats, assert_formats_with_config, fixture, format_attribute};
use crate::Config;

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
        fixture!("skip/block_comment_after_hash.rs"),
        fixture!("skip/line_comment_after_hash.rs"),
        fixture!("skip/block_comment_after_spec.rs"),
        fixture!("skip/line_comment_after_spec.rs"),
    ] {
        assert_eq!(format_attribute(input, &Config::default()), None, "{input}");
    }
}

#[test]
fn changes_spacing_around_comments_after_spec() {
    for (input, expected) in [
        ("#[ spec /* keep */ (pure)]", "#[spec/* keep */(pure)]"),
        (
            fixture!("change/decoded_line_comment_after_spec.in.rs"),
            fixture!("change/decoded_line_comment_after_spec.out.rs"),
        ),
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
fn changes_block_expression_comments() {
    let input = fixture!("change/block_expression_comments.in.rs");
    let expected = fixture!("change/block_expression_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_trailing_field_comments() {
    let input = fixture!("change/trailing_field_comments.in.rs");
    let expected = fixture!("change/trailing_field_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_leading_field_comment() {
    let input = fixture!("keep/leading_field_comment.rs");
    assert_formats(input, input);
}

#[test]
fn skips_verbatim_trailing_line_comment() {
    let input = fixture!("skip/verbatim_trailing_line_comment.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn skips_verbatim_inline_block_comment() {
    let input = fixture!("skip/verbatim_inline_block_comment.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn changes_blank_lines_and_bare_comments() {
    let cases = [
        (
            "#[spec(\n \t\nrequires: true,\n)]",
            "#[spec(requires: true)]",
        ),
        (
            fixture!("change/bare_field_comment.in.rs"),
            fixture!("change/bare_field_comment.out.rs"),
        ),
        (
            fixture!("change/bare_list_comment.in.rs"),
            fixture!("change/bare_list_comment.out.rs"),
        ),
    ];
    for (input, expected) in cases {
        assert_formats(input, expected);
    }
}

#[test]
fn keeps_trailing_bare_comment() {
    let input = fixture!("keep/trailing_bare_comment.rs");
    assert_formats(input, input);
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
fn changes_payloads_with_comments() {
    for (input, expected) in [
        (
            "#[spec(requires:true /* first attribute */)]",
            "#[spec(requires: true /* first attribute */)]",
        ),
        (
            fixture!("change/comment_scope.in.rs"),
            fixture!("change/comment_scope.out.rs"),
        ),
        (
            fixture!("change/nested_block_comment.in.rs"),
            fixture!("change/nested_block_comment.out.rs"),
        ),
        (
            fixture!("change/comment_after_open_paren.in.rs"),
            fixture!("change/comment_after_open_paren.out.rs"),
        ),
        (
            fixture!("change/comment_in_block.in.rs"),
            fixture!("change/comment_in_block.out.rs"),
        ),
        (
            fixture!("change/comment_in_call.in.rs"),
            fixture!("change/comment_in_call.out.rs"),
        ),
        (
            fixture!("change/field_doc_comment.in.rs"),
            fixture!("change/field_doc_comment.out.rs"),
        ),
    ] {
        assert_formats(input, expected);
    }
}

#[test]
fn changes_comment_after_literal() {
    let input = fixture!("change/comment_after_literal.in.rs");
    let expected = fixture!("change/comment_after_literal.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_comments_on_both_conditions() {
    let input = fixture!("keep/comments_on_both_conditions.rs");
    assert_formats(input, input);
}

#[test]
fn changes_comments_in_field_order() {
    let input = fixture!("change/comments_in_field_order.in.rs");
    let expected = fixture!("change/comments_in_field_order.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_consecutive_precondition_comments() {
    let input = fixture!("change/consecutive_precondition_comments.in.rs");
    let expected = fixture!("change/consecutive_precondition_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_commented_tuple_capture() {
    let input = fixture!("change/commented_tuple_capture.in.rs");
    let expected = fixture!("change/commented_tuple_capture.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_repeated_field_comments() {
    let input = fixture!("change/repeated_field_comments.in.rs");
    let expected = fixture!("change/repeated_field_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_outdented_precondition() {
    let input = fixture!("change/outdented_precondition.in.rs");
    let expected = fixture!("change/outdented_precondition.out.rs");
    assert_formats_with_config(input, expected, &Config::default(), "    ");
}

#[test]
fn changes_commented_field_capture() {
    let input = fixture!("change/commented_field_capture.in.rs");
    let expected = fixture!("change/commented_field_capture.out.rs");
    assert_formats_with_config(input, expected, &Config::default(), "    ");
}

#[test]
fn changes_commented_range_check() {
    let input = fixture!("change/commented_range_check.in.rs");
    let expected = fixture!("change/commented_range_check.out.rs");
    assert_formats_with_config(input, expected, &Config::default(), "    ");
}

#[test]
fn changes_commented_snapshot() {
    let input = fixture!("change/commented_snapshot.in.rs");
    let expected = fixture!("change/commented_snapshot.out.rs");
    assert_formats_with_config(input, expected, &Config::default(), "    ");
}

#[test]
fn changes_split_precondition() {
    let input = fixture!("change/split_precondition.in.rs");
    let expected = fixture!("change/split_precondition.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_split_postcondition() {
    let input = fixture!("change/split_postcondition.in.rs");
    let expected = fixture!("change/split_postcondition.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_split_invariant() {
    let input = fixture!("change/split_invariant.in.rs");
    let expected = fixture!("change/split_invariant.out.rs");
    assert_formats(input, expected);
}

#[test]
fn skips_comment_before_list_closure() {
    let input = fixture!("skip/comment_before_list_closure.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}
