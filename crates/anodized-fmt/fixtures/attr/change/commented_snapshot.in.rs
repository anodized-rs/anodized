    #[spec(
        // Must capture the data
         captures:  snapshot = data.clone(),
             // Data must not be empty
        requires: !data.is_empty(),
    // Result reflects the snapshot
        ensures: |output| output == snapshot.len(),
    )]
