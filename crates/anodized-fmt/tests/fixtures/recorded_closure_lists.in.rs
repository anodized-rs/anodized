#[spec(
    ensures: |_| {
        // list
    },
    requires: [
        ready,
    ],
    // Check the bounds.
    #[cfg(unix)]
    ensures: |(lo, hi)| [
        lo < hi,
    ],
    ensures: |x| [
        x > 0,
    ],
)]
