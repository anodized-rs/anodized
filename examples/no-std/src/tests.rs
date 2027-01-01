extern crate std;

use anodized::result::{PostError, PreError, try_call};
use proptest::prelude::*;
use quickcheck::{QuickCheck, TestResult};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn proptest_spec(x: i32, y: i32) {
        match try_call! { crate::distance(x, y) } {
            Ok(_) => {}
            Err(PreError) => prop_assume!(false),
            Err(PostError(output)) => {
                prop_assert!(false, "postcondition failed for output {}", output);
            }
        }
    }
}

#[test]
fn quickcheck_spec() {
    QuickCheck::new()
        .tests(10_000)
        .quickcheck(property as fn(i32, i32) -> TestResult);
}

fn property(x: i32, y: i32) -> TestResult {
    match try_call! { crate::distance(x, y) } {
        Ok(_) => TestResult::passed(),
        Err(PreError) => TestResult::discard(),
        Err(PostError(output)) => {
            TestResult::error(std::format!("postcondition failed for output {output}"))
        }
    }
}
