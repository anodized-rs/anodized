use super::assert_formats;
use indoc::indoc;

#[test]
fn keeps_empty_and_comment_only_lists_compact() {
    let input = "#[spec(requires: [], ensures: [/* note */])]";
    assert_formats(input, input);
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
