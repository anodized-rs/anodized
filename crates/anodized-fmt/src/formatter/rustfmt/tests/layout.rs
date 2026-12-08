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
    let input = "#[spec(requires:balance>=amount,ensures:remaining>=0)]";
    let expected = indoc! {"
        #[spec(
            requires: balance >= amount,
            ensures: remaining >= 0,
        )]"};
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
    let input = indoc! {"
        #[spec(

                requires: x > 0, ensures: |output| output > 0, )]"};
    let expected = "#[spec(requires: x > 0, ensures: |output| output > 0)]";
    assert_formats(input, expected);
}

#[test]
fn wraps_multiple_fields_in_their_original_order() {
    let input = indoc! {"
        #[spec(requires: *balance >= amount,maintains: *balance >= 0,
                    captures: initial_balance = *balance, ensures: *balance == initial_balance - amount,)]"};
    let expected = indoc! {"
        #[spec(
            requires: *balance >= amount,
            maintains: *balance >= 0,
            captures: initial_balance = *balance,
            ensures: *balance == initial_balance - amount,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn compacts_a_postcondition_with_a_named_binding() {
    let input = indoc! {"
        #[spec(    ensures: |result|
                result % 2 == 0,
        )]"};
    let expected = "#[spec(ensures: |result| result % 2 == 0)]";
    assert_formats(input, expected);
}

#[test]
fn formats_a_tuple_capture() {
    let input = "#[spec(captures: (x,   y,    z) = point, ensures: x < 100 && y < 100 && z < 100)]";
    let expected = indoc! {"
        #[spec(
            captures: (x, y, z) = point,
            ensures: x < 100 && y < 100 && z < 100,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_struct_capture() {
    let input = "#[spec(captures: Person { name, age } = person.clone(), ensures: age >= 0)]";
    let expected = indoc! {"
        #[spec(
            captures: Person { name, age } = person.clone(),
            ensures: age >= 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_nested_tuple_capture() {
    let input = "#[spec(captures: Some( (a,   b)) = data.as_ref(), ensures: a > 0 && b > 0)]";
    let expected = indoc! {"
        #[spec(
            captures: Some((a, b)) = data.as_ref(),
            ensures: a > 0 && b > 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_capture_binding() {
    let input = indoc! {"
        #[spec(captures: inner_tuple = data,
                    ensures: inner_tuple.is_some())]"};
    let expected = indoc! {"
        #[spec(
            captures: inner_tuple = data,
            ensures: inner_tuple.is_some(),
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_capture_between_conditions() {
    let input = indoc! {"
        #[spec(
            requires: *balance > 0, captures: initial = *balance,
            ensures: |result| result == initial - amount
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: *balance > 0,
            captures: initial = *balance,
            ensures: |result| result == initial - amount,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn compacts_a_single_field_with_a_trailing_comma() {
    let input = indoc! {"
        #[spec(
            requires: x > 0,
        )]"};
    let expected = "#[spec(requires: x > 0)]";
    assert_formats(input, expected);
}

#[test]
fn keeps_a_compact_closure() {
    let input = "#[spec(ensures: |output| output == 1)]";
    assert_formats(input, input);
}

#[test]
fn compacts_qualifiers() {
    let input = indoc! {"
        #[spec(
            infallible,
            deterministic,
        )]"};
    let expected = "#[spec(infallible, deterministic)]";
    assert_formats(input, expected);
}

#[test]
fn keeps_a_conditional_field_on_its_own_line() {
    let input = indoc! {"
        #[spec(
            #[cfg(unix)]
            requires: x > 0,
        )]"};
    assert_formats(input, input);
}
