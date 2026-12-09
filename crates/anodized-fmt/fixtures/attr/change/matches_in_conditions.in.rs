    #[spec(
        requires: matches!(self.state, State::Idle),
        maintains: matches!(self.state,
            State::Idle |
            State::Running |
            State::Finished),
             ensures: matches!(self.state, State::Running),)]
