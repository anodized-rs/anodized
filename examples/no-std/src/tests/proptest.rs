use anodized::result::{PostError, PreError, try_call};

use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn test_spec(x: i32, y: i32) {
        // Use Anodized's `try_call!` macro to defer acting on spec violations.
        let result = try_call! {
            crate::distance(x, y)
        };
        match result {
            // Successful call.
            Ok(_) => {},
            // When preconditions are violated, reject the input.
            Err(PreError) => prop_assume!(false),
            // When postconditions are violated, panic to signal a counter-example.
            Err(PostError(output)) => {
                panic!("postcondition failed on (x: {x}, y: {y}) -> {output}");
            }
        }
    }
}
