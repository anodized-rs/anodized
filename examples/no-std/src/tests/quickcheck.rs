extern crate std;

use anodized::result::{PostError, PreError, try_call};

use quickcheck::{QuickCheck, TestResult};

#[test]
fn test_spec() {
    QuickCheck::new()
        .tests(10_000)
        .quickcheck(test_spec_property as fn(i32, i32) -> TestResult);
}

fn test_spec_property(x: i32, y: i32) -> TestResult {
    match try_call! { crate::distance(x, y) } {
        Ok(_) => TestResult::passed(),
        Err(PreError) => TestResult::discard(),
        Err(PostError(output)) => {
            TestResult::error(std::format!("postcondition failed for output {output}"))
        }
    }
}
