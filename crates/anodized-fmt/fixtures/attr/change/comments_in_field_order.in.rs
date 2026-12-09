#[spec(
 // This ensures the output is positive
         ensures: |output| output > x,
    // This is a precondition
    requires: x > 0,
)]
