#[spec(
    requires: [
            // x must be positive
        x > 0,
        // y must be positive
        y > 0,
                // z must be positive
        z > 0,
    ],
    ensures: |output| output > 0,
)]
