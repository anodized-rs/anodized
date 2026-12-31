use super::test_util::{
    assert_formats, assert_formats_with_config, fixture, format_attribute,
    format_attribute_with_indent,
};
use crate::Config;

#[test]
fn keeps_empty_and_comment_only_lists_compact() {
    let input = "#[spec(requires: [], ensures: [/* note */])]";
    assert_formats(input, input);
}

#[test]
fn skips_list_header_comment() {
    let input = fixture!("skip/list_header_comment.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn skips_list_header_comment_with_sibling() {
    let input = fixture!("skip/list_header_comment_with_sibling.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn changes_capture_pattern_comments() {
    let input = fixture!("change/capture_pattern_comments.in.rs");
    let expected = fixture!("change/capture_pattern_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_precondition_comments() {
    let input = fixture!("change/precondition_comments.in.rs");
    let expected = fixture!("change/precondition_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_closure_list() {
    let input = fixture!("change/closure_list.in.rs");
    let expected = fixture!("change/closure_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_recorded_closure_lists() {
    let input = fixture!("keep/recorded_closure_lists.rs");
    assert_formats(input, input);
}

#[test]
fn keeps_list_indices_across_all_three_field_combinations() {
    let fields = [
        ("ensures:|x|[x>0]", "ensures: |x| [\n        x > 0,\n    ]"),
        ("requires:[ready]", "requires: [\n        ready,\n    ]"),
        ("ensures:|_|[]", "ensures: |_| []"),
        ("captures:[a,b]=pair", "captures: [a, b] = pair"),
    ];
    for (first, expected_first) in fields {
        for (middle, expected_middle) in fields {
            for (last, expected_last) in fields {
                let input = format!("#[spec(\n// contracts\n{first},{middle},{last})]");
                let expected = format!(
                    "#[spec(\n    // contracts\n    {expected_first},\n    {expected_middle},\n    {expected_last},\n)]"
                );
                assert_formats(&input, &expected);
            }
        }
    }
}

#[test]
fn changes_typed_closure_lists() {
    let input = fixture!("change/typed_closure_lists.in.rs");
    let expected = fixture!("change/typed_closure_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_pipes_and_indexing() {
    let input = fixture!("change/pipes_and_indexing.in.rs");
    let expected = fixture!("change/pipes_and_indexing.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_duplicated_field_header() {
    let input = fixture!("change/duplicated_field_header.in.rs");
    let expected = fixture!("change/duplicated_field_header.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_mixed_closure_lists() {
    let input = fixture!("change/mixed_closure_lists.in.rs");
    let expected = fixture!("change/mixed_closure_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_comment_only_closure_indent() {
    let input = fixture!("keep/comment_only_closure_indent.rs");
    let formatted = format_attribute(input, &Config::default()).unwrap();
    pretty_assertions::assert_eq!(formatted, input);
}

#[test]
fn changes_closure_block_before_list() {
    let input = fixture!("change/closure_block_before_list.in.rs");
    let expected = fixture!("change/closure_block_before_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_invariant_comments() {
    let input = fixture!("change/invariant_comments.in.rs");
    let expected = fixture!("change/invariant_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_slice_capture_followed_by_assignment() {
    let input = "#[spec(captures: [r,g,b] = rgb, ensures: r + g + b == 255)]";
    let expected = "#[spec(captures: [r, g, b] = rgb, ensures: r + g + b == 255)]";
    assert_formats(input, expected);
}

#[test]
fn keeps_wildcard_slice_capture() {
    let input = fixture!("keep/wildcard_slice_capture.rs");
    assert_formats(input, input);
}

#[test]
fn changes_slice_and_struct_captures() {
    let input = fixture!("change/slice_and_struct_captures.in.rs");
    let expected = fixture!("change/slice_and_struct_captures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_tuple_and_struct_captures() {
    let input = fixture!("change/tuple_and_struct_captures.in.rs");
    let expected = fixture!("change/tuple_and_struct_captures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_postcondition_closures() {
    let input = fixture!("change/postcondition_closures.in.rs");
    let expected = fixture!("change/postcondition_closures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_comment_before_precondition_list() {
    let input = fixture!("change/comment_before_precondition_list.in.rs");
    let expected = fixture!("change/comment_before_precondition_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_capture_and_postcondition_lists() {
    let input = fixture!("change/capture_and_postcondition_lists.in.rs");
    let expected = fixture!("change/capture_and_postcondition_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_trailing_list_comment() {
    let input = fixture!("change/trailing_list_comment.in.rs");
    let expected = fixture!("change/trailing_list_comment.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_single_item_list_comment() {
    let input = fixture!("change/single_item_list_comment.in.rs");
    let expected = fixture!("change/single_item_list_comment.out.rs");
    assert_formats(input, expected);
}

#[test]
fn changes_nested_comment_only_list() {
    let input = fixture!("change/nested_comment_only_list.in.rs");
    let expected = fixture!("change/nested_comment_only_list.out.rs");
    let formatted = format_attribute_with_indent(input, &Config::default(), "        ");
    pretty_assertions::assert_eq!(formatted.as_deref(), Some(expected));
}

#[test]
fn changes_tabbed_closure_parameters() {
    let config = Config {
        max_width: 60,
        hard_tabs: true,
        ..Config::default()
    };
    let input = fixture!("change/tabbed_closure_parameters.in.rs");
    let expected = fixture!("change/tabbed_closure_parameters.out.rs");
    assert_formats_with_config(input, expected, &config, "\t");
}
