#[spec(
    requires: x > 0,
        // Post-conditions about the result
    ensures: |output| output > x &&
             output < 100,
)]
