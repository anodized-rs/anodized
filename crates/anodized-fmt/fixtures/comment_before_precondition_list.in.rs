#[spec(
         // Multiple preconditions using array syntax
    requires: [
        x > 0,
        y > 0,
        z > 0,
    ],
    ensures: |output| output > 0,
)]
