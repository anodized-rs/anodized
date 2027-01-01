use anodized::result::{PostError, PreError, try_call};

use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn test_spec(x: i32, y: i32) {
        match try_call! { crate::distance(x, y) } {
            Ok(_) => {}
            Err(PreError) => prop_assume!(false),
            Err(PostError(output)) => {
                prop_assert!(false, "postcondition failed for output {}", output);
            }
        }
    }
}
