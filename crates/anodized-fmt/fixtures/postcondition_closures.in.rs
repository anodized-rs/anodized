#[spec(
    requires: x > 0,
         // Multiple post-conditions using array syntax
    ensures: [
        |output| output > x,
        |output| output < 100,
    ],
)]
