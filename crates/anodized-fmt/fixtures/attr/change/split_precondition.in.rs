#[spec(
           // Preconditions for all three inputs
    requires: x > 0 &&
              y > 0 &&
              z > 0,
    ensures: |output| output > 0,
)]
