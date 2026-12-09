use super::{assert_formats, format_attribute};
use crate::Config;
use indoc::indoc;

#[test]
fn keeps_empty_and_comment_only_lists_compact() {
    let input = "#[spec(requires: [], ensures: [/* note */])]";
    assert_formats(input, input);
}

#[test]
fn skips_formatting_on_field_heading_comments() {
    let input = indoc! {"
        #[spec(requires: /* contract */ [

                ready])]"};
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn skips_formatting_on_field_heading_comments_with_other_formattable_field() {
    let input = indoc! {"
        #[spec(requires: /* contract */ [

                ready],
               ensures: [something])]"};
    assert_eq!(format_attribute(input, &Config::default()), None);
}

#[test]
fn keeps_comments_on_capture_patterns() {
    let input = indoc! {"
        #[spec(
                // Comment on requires clause
            requires: active,
                   // Comment on captures clause array
            captures: [
                       // Capture 1st
                [first , second , third] = values,
            // Capture 2nd
                State { active , count } = state.clone(),
            ],
            ensures: first + second + third == count,
        )]"};
    let expected = indoc! {"
        #[spec(
            // Comment on requires clause
            requires: active,
            // Comment on captures clause array
            captures: [
                // Capture 1st
                [first, second, third] = values,
                // Capture 2nd
                State { active, count } = state.clone(),
            ],
            ensures: first + second + third == count,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn keeps_comments_on_preconditions() {
    let input = indoc! {"
        #[spec(
            requires: [
                    // x must be positive
                x > 0,
                // y must be positive
                y > 0,
                        // z must be positive
                z > 0,
            ],
            ensures: |output| output > 0,
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: [
                // x must be positive
                x > 0,
                // y must be positive
                y > 0,
                // z must be positive
                z > 0,
            ],
            ensures: |output| output > 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn preserves_a_closure_returning_a_list() {
    let input = indoc! {"
        #[spec(
            requires: x > 0,
            ensures: |output| [
                        // result is greater than input
                output > x,
                // result is less than 100
                output < 100,
            ],
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: x > 0,
            ensures: |output| [
                // result is greater than input
                output > x,
                // result is less than 100
                output < 100,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn rejoins_only_the_recorded_closure_lists() {
    let input = indoc! {"
        #[spec(
            ensures: |_| {
                // list
            },
            requires: [
                ready,
            ],
            // Check the bounds.
            #[cfg(unix)]
            ensures: |(lo, hi)| [
                lo < hi,
            ],
            ensures: |x| [
                x > 0,
            ],
        )]"};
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
    let input = indoc! {"
        #[spec(
            ensures:async move |(a,b): (i32,i32)| [a>b],
            ensures:move |bytes: [u8; 2],| [bytes[0]>0],
            ensures:|result: Result<A,B>| [result.is_ok()]
        )]"};
    let expected = indoc! {"
        #[spec(
            ensures: async move |(a, b): (i32, i32)| [
                a > b,
            ],
            ensures: move |bytes: [u8; 2]| [
                bytes[0] > 0,
            ],
            ensures: |result: Result<A, B>| [
                result.is_ok(),
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn distinguishes_pattern_pipes_from_operators_and_indexing() {
    let input = indoc! {"
        #[spec(
            ensures:|y| mask | [y],
            ensures:|z| [z][0],
            ensures:|(Ok(x) | Err(x))| [x>0]
        )]"};
    let expected = indoc! {"
        #[spec(
            ensures: |y| mask | [y],
            ensures: |z| [z][0],
            ensures: |(Ok(x) | Err(x))| [
                x > 0,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn preserves_comments_on_both_sides_of_a_duplicated_field_header() {
    let input = indoc! {"
        #[spec(requires:[ready], // prior field
        // bounds
        #[cfg(any(unix,windows))] ensures: |x| [
        //
        x>0, // list
        //
        x<4])]"};
    let expected = indoc! {"
        #[spec(
            requires: [
                ready,
            ], // prior field
            // bounds
            #[cfg(any(unix, windows))]
            ensures: |x| [
                //
                x > 0, // list
                //
                x < 4,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn rejoins_a_comment_only_closure_list_between_empty_and_nonempty_lists() {
    let input = "#[spec(requires: [], ensures: |_| [/* note */], ensures: |x| [x > 0])]";
    let expected = indoc! {"
        #[spec(
            requires: [],
            ensures: |_| [/* note */],
            ensures: |x| [
                x > 0,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn preserves_a_comment_only_closure_array_and_its_indentation() {
    let input = indoc! {"
        #[spec(
            ensures: |_| [
                // No conditions here.
            ],
            ensures: |x| [
                x > 0,
            ],
        )]"};
    let formatted = format_attribute(input, &Config::default()).unwrap();
    pretty_assertions::assert_eq!(formatted, input);
}

#[test]
fn rustfmt_adding_a_block_to_an_earlier_closure_does_not_shift_list_indices() {
    let input = indoc! {r#"
        #[spec(
            requires:[ready],
            ensures: |x| check(
                // ordinary call
                x),
            ensures: |x| [matches!(x, Some(_)), tag::<A,B>(x) == "}, ensures: [_, // list"]
        )]"#};
    let expected = indoc! {r#"
        #[spec(
            requires: [
                ready,
            ],
            ensures: |x| {
                check(
                    // ordinary call
                    x,
                )
            },
            ensures: |x| [
                matches!(x, Some(_)),
                tag::<A, B>(x) == "}, ensures: [_, // list",
            ],
        )]"#};
    assert_formats(input, expected);
}

#[test]
fn keeps_comments_on_invariants() {
    let input = indoc! {"
        #[spec(
            maintains: [
                // count is non-negative
                self.count >= 0,
                    // state is active
                self.active,
            ],
            ensures: |output| output == self.count,
        )]"};
    let expected = indoc! {"
        #[spec(
            maintains: [
                // count is non-negative
                self.count >= 0,
                // state is active
                self.active,
            ],
            ensures: |output| output == self.count,
        )]"};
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
    let input = indoc! {"
        #[spec(
            captures: [
                _, //
                value,
            ] = pair,
        )]"};
    assert_formats(input, input);
}

#[test]
fn formats_a_list_of_slice_and_struct_captures() {
    let input = indoc! {"
        #[spec(
            captures: [[first,
                        second,
                        third] = values,
                       State { active, count } = state.clone()],
            requires: active,
            ensures: first + second + third == count
        )]"};
    let expected = indoc! {"
        #[spec(
            captures: [
                [first, second, third] = values,
                State { active, count } = state.clone(),
            ],
            requires: active,
            ensures: first + second + third == count,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_list_of_tuple_and_struct_captures() {
    let input = indoc! {"
        #[spec(
            captures: [
                (x, y) = position, (vx, vy) = velocity,
                PhysicsState {mass, friction} = state.clone()
            ],
            ensures: x >= 0 && y >= 0
        )]"};
    let expected = indoc! {"
        #[spec(
            captures: [
                (x, y) = position,
                (vx, vy) = velocity,
                PhysicsState { mass, friction } = state.clone(),
            ],
            ensures: x >= 0 && y >= 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn preserves_a_list_of_postcondition_closures() {
    let input = indoc! {"
        #[spec(
            requires: x > 0,
                 // Multiple post-conditions using array syntax
            ensures: [
                |output| output > x,
                |output| output < 100,
            ],
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: x > 0,
            // Multiple post-conditions using array syntax
            ensures: [
                |output| output > x,
                |output| output < 100,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_a_precondition_list_after_a_comment() {
    let input = indoc! {"
        #[spec(
                 // Multiple preconditions using array syntax
            requires: [
                x > 0,
                y > 0,
                z > 0,
            ],
            ensures: |output| output > 0,
        )]"};
    let expected = indoc! {"
        #[spec(
            // Multiple preconditions using array syntax
            requires: [
                x > 0,
                y > 0,
                z > 0,
            ],
            ensures: |output| output > 0,
        )]"};
    assert_formats(input, expected);
}

#[test]
fn formats_capture_and_postcondition_lists_in_one_attribute() {
    let input = indoc! {"
        #[spec(
            requires: x > 0,
                 // Capture initial values
            captures: [
                old_x = x,
                old_y = y,
            ],
                // Multiple post-conditions
            ensures: [
                |output| output > old_x,
                |output| output > old_y,
            ],
        )]"};
    let expected = indoc! {"
        #[spec(
            requires: x > 0,
            // Capture initial values
            captures: [
                old_x = x,
                old_y = y,
            ],
            // Multiple post-conditions
            ensures: [
                |output| output > old_x,
                |output| output > old_y,
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn adds_a_terminal_comma_before_a_trailing_list_comment() {
    let input = indoc! {"
        #[spec(requires: [is_ready(x) // checked last
        ],)]"};
    let expected = indoc! {"
        #[spec(
            requires: [
                is_ready(x), // checked last
            ],
        )]"};
    assert_formats(input, expected);
}

#[test]
fn preserves_a_single_item_list_with_a_comment() {
    let input = indoc! {"
        #[spec(requires: [
        // positive
        x > 0])]"};
    let expected = indoc! {"
        #[spec(
            requires: [
                // positive
                x > 0,
            ],
        )]"};
    assert_formats(input, expected);
}
