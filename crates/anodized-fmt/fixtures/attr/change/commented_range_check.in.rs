    #[spec(
               // Input must be in valid range
           requires: input >= 0 && input <= 100,
    // Output indicates validity
        ensures: |output| output == true,
    )]
