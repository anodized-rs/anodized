#[spec(
    requires: [
        ready,
    ], // prior field
    // bounds
    #[cfg(any(unix, windows))]
    ensures: |x| [
        //
        x > 0, // list
        //
        x < 4,
    ],
)]
