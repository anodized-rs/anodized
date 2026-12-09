use super::{assert_formats, format_attribute};
use crate::Config;
use indoc::indoc;

#[test]
fn keeps_a_single_qualifier_compact() {
    let input = "#[spec(pure)]";
    assert_formats(input, input);
}

#[test]
fn formats_a_simple_precondition() {
    let input = "#[spec(requires:x>0)]";
    let expected = "#[spec(requires: x > 0)]";
    assert_formats(input, expected);
}

#[test]
fn wraps_fields_that_exceed_the_configured_width() {
    let config = Config {
        max_width: 40,
        ..Config::default()
    };
    let input = fixture!("change/field_width.in.rs");
    let expected = fixture!("change/field_width.out.rs");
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

#[test]
fn compacts_fields_across_a_blank_line() {
    let input = fixture!("change/fields_across_blank_line.in.rs");
    let expected = fixture!("change/fields_across_blank_line.out.rs");
    assert_formats(input, expected);
}

#[test]
fn wraps_multiple_fields_in_their_original_order() {
    let input = fixture!("change/field_order.in.rs");
    let expected = fixture!("change/field_order.out.rs");
    assert_formats(input, expected);
}

#[test]
fn compacts_a_postcondition_with_a_named_binding() {
    let input = fixture!("change/named_postcondition.in.rs");
    let expected = fixture!("change/named_postcondition.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_tuple_capture() {
    let input = fixture!("change/tuple_capture.in.rs");
    let expected = fixture!("change/tuple_capture.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_struct_capture() {
    let input = "#[spec(captures: Person { name, age } = person.clone(), ensures: age >= 0)]";
    assert_formats(input, input);
}

#[test]
fn formats_a_nested_tuple_capture() {
    let input = fixture!("change/nested_tuple_capture.in.rs");
    let expected = fixture!("change/nested_tuple_capture.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_capture_binding() {
    let input = fixture!("change/capture_binding.in.rs");
    let expected = fixture!("change/capture_binding.out.rs");
    assert_formats(input, expected);
}

#[test]
fn formats_a_capture_between_conditions() {
    let input = fixture!("change/capture_between_conditions.in.rs");
    let expected = fixture!("change/capture_between_conditions.out.rs");
    assert_formats(input, expected);
}

#[test]
fn compacts_a_single_field_with_a_trailing_comma() {
    let input = fixture!("change/single_field_trailing_comma.in.rs");
    let expected = fixture!("change/single_field_trailing_comma.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_a_compact_closure() {
    let input = "#[spec(ensures: |output| output == 1)]";
    assert_formats(input, input);
}

#[test]
fn compacts_qualifiers() {
    let input = fixture!("change/qualifiers.in.rs");
    let expected = fixture!("change/qualifiers.out.rs");
    assert_formats(input, expected);
}

#[test]
fn keeps_a_conditional_field_on_its_own_line() {
    let input = fixture!("keep/conditional_field.rs");
    assert_formats(input, input);
}
