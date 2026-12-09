use super::{
    assert_formats, assert_formats_with_config, format_attribute, format_attribute_with_indent,
};
use crate::Config;

#[test]
fn keeps_empty_and_comment_only_lists_compact() {
    let input = "#[spec(requires: [], ensures: [/* note */])]";
    assert_formats(input, input);
}

#[test]
fn skips_formatting_on_field_heading_comments() {
    let input = fixture!("fail/list_header_comment.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn skips_formatting_on_field_heading_comments_with_other_formattable_field() {
    let input = fixture!("fail/list_header_comment_with_sibling.rs");
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn keeps_comments_on_capture_patterns() {
    let input = fixture!("change/capture_pattern_comments.in.rs");
    let expected = fixture!("change/capture_pattern_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_comments_on_preconditions() {
    let input = fixture!("change/precondition_comments.in.rs");
    let expected = fixture!("change/precondition_comments.out.rs");
    assert_formats(input, expected);
}

#[test]
fn preserves_a_closure_returning_a_list() {
    let input = fixture!("change/closure_list.in.rs");
    let expected = fixture!("change/closure_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn rejoins_only_the_recorded_closure_lists() {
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
fn rejoins_qualified_closures_with_typed_or_destructured_inputs() {
    let input = fixture!("change/typed_closure_lists.in.rs");
    let expected = fixture!("change/typed_closure_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn distinguishes_pattern_pipes_from_operators_and_indexing() {
    let input = fixture!("change/pipes_and_indexing.in.rs");
    let expected = fixture!("change/pipes_and_indexing.out.rs");
    assert_formats(input, expected);
}

#[test]
fn preserves_comments_on_both_sides_of_a_duplicated_field_header() {
    let input = fixture!("change/duplicated_field_header.in.rs");
    let expected = fixture!("change/duplicated_field_header.out.rs");
    assert_formats(input, expected);
}

#[test]
fn rejoins_a_comment_only_closure_list_between_empty_and_nonempty_lists() {
    let input = fixture!("change/mixed_closure_lists.in.rs");
    let expected = fixture!("change/mixed_closure_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn preserves_a_comment_only_closure_array_and_its_indentation() {
    let input = fixture!("keep/comment_only_closure_indent.rs");
    let formatted = format_attribute(input, &Config::default()).unwrap();
    pretty_assertions::assert_eq!(formatted, input);
}

#[test]
fn rustfmt_adding_a_block_to_an_earlier_closure_does_not_shift_list_indices() {
    let input = fixture!("change/closure_block_before_list.in.rs");
    let expected = fixture!("change/closure_block_before_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_comments_on_invariants() {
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
fn preserves_a_wildcard_and_bare_comment_in_a_slice_capture() {
    let input = fixture!("keep/wildcard_slice_capture.rs");
    assert_formats(input, input);
}

#[test]
fn formats_a_list_of_slice_and_struct_captures() {
    let input = fixture!("change/slice_and_struct_captures.in.rs");
    let expected = fixture!("change/slice_and_struct_captures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_list_of_tuple_and_struct_captures() {
    let input = fixture!("change/tuple_and_struct_captures.in.rs");
    let expected = fixture!("change/tuple_and_struct_captures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn preserves_a_list_of_postcondition_closures() {
    let input = fixture!("change/postcondition_closures.in.rs");
    let expected = fixture!("change/postcondition_closures.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_precondition_list_after_a_comment() {
    let input = fixture!("change/comment_before_precondition_list.in.rs");
    let expected = fixture!("change/comment_before_precondition_list.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_capture_and_postcondition_lists_in_one_attribute() {
    let input = fixture!("change/capture_and_postcondition_lists.in.rs");
    let expected = fixture!("change/capture_and_postcondition_lists.out.rs");
    assert_formats(input, expected);
}

#[test]
fn adds_a_terminal_comma_before_a_trailing_list_comment() {
    let input = fixture!("change/trailing_list_comment.in.rs");
    let expected = fixture!("change/trailing_list_comment.out.rs");
    assert_formats(input, expected);
}

#[test]
fn preserves_a_single_item_list_with_a_comment() {
    let input = fixture!("change/single_item_list_comment.in.rs");
    let expected = fixture!("change/single_item_list_comment.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_nested_comment_only_list() {
    let input = fixture!("change/nested_comment_only_list.in.rs");
    let expected = fixture!("change/nested_comment_only_list.out.rs");
    let formatted = format_attribute_with_indent(input, &Config::default(), "        ");
    pretty_assertions::assert_eq!(formatted.as_deref(), Some(expected));
}

#[test]
fn wrapped_closure_parameters_keep_tab_indentation_and_literal_contents() {
    let config = Config {
        max_width: 60,
        hard_tabs: true,
        ..Config::default()
    };
    let input = fixture!("change/tabbed_closure_parameters.in.rs");
    let expected = fixture!("change/tabbed_closure_parameters.out.rs");
    assert_formats_with_config(input, expected, &config, "\t");
}
