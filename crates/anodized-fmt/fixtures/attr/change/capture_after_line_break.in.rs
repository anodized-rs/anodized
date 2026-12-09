    #[spec(
        requires: x > 0, captures:
                           old_val = self.current(),
        ensures: |output| output >     old_val,
    )]
