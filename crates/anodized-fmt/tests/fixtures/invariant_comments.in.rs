#[spec(
    maintains: [
        // count is non-negative
        self.count >= 0,
            // state is active
        self.active,
    ],
    ensures: |output| output == self.count,
)]
