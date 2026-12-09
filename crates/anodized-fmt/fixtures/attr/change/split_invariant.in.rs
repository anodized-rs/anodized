#[spec(
          // Invariants for the method
    maintains: self.count >= 0 &&
               self.active,
    ensures: |output| output == self.count,
)]
