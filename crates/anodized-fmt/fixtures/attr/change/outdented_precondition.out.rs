    #[spec(
        // Value must not be zero
        requires: value != 0,
        // Must return positive result
        ensures: |output| output > 0,
    )]
