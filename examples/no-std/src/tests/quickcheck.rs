extern crate std;

use anodized::result::{try_call, PostError, PreError};

use quickcheck::{QuickCheck, TestResult};

#[test]
fn test_spec() {
    QuickCheck::new()
        .tests(10_000)
        .quickcheck(test_spec_property as fn(i32, i32) -> TestResult);
}

fn test_spec_property(x: i32, y: i32) -> TestResult {
    // Use Anodized's `try_call!` macro to defer acting on spec violations.
    let result = try_call! {
        crate::distance(x, y)
    };
    match result {
        // Successful call.
        Ok(_) => TestResult::passed(),
        // When preconditions are violated, reject the input.
        Err(PreError) => TestResult::discard(),
        // When postconditions are violated, fail to signal a counter-example.
        Err(PostError(_)) => TestResult::error("postcondition failed"),
    }
}
