#[spec(
    // First input must be positive
        // Another comment about the precondition
    requires: a > 0,
    // Result is positive
    ensures: |output| output > 0,
)]
