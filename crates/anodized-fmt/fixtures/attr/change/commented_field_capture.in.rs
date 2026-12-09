    #[spec(
                // Captures the base value
            captures : initial_base = self.base,
    // Base must be positive
        requires: self.base > 0,
            // Result combines base and value
        ensures: |output| output == initial_base + value,
    )]
