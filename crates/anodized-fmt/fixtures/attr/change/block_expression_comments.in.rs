#[spec(
    requires: {
        // Just a longer way of writing `true` :)
        let x = a;
        x > 0
    },
            // Result is positive
    ensures: *output > 0,
)]
