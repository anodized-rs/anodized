#[spec(
    requires: x > 0,
    ensures: |output| [
                // result is greater than input
        output > x,
        // result is less than 100
        output < 100,
    ],
)]
