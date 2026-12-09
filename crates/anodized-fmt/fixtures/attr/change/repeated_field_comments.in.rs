#[spec(
    // Capture initial balance
    // Balance must be positive before withdrawal
    captures: initial = *balance,
    // Balance must be positive before withdrawal
    requires: *balance > 0,
    // Ensure correct calculation
        // Result should be initial balance minus amount
    ensures: |result| result == initial - amount,
)]
