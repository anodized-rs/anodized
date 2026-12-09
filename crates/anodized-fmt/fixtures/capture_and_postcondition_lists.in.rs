#[spec(
    requires: x > 0,
         // Capture initial values
    captures: [
        old_x = x,
        old_y = y,
    ],
        // Multiple post-conditions
    ensures: [
        |output| output > old_x,
        |output| output > old_y,
    ],
)]
