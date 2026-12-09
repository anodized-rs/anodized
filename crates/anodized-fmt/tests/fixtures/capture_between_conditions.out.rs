#[spec(
    requires: *balance > 0,
    captures: initial = *balance,
    ensures: |result| result == initial - amount,
)]
