#[spec(
    requires: *balance >= amount,
    maintains: *balance >= 0,
    captures: initial_balance = *balance,
    ensures: *balance == initial_balance - amount,
)]
