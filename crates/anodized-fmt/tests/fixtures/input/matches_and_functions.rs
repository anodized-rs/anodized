use anodized::spec;

#[spec]
impl Job {
    #[spec(
        requires: matches!(self.state, State::Idle),
        maintains: matches!(self.state,
            State::Idle |
            State::Running |
            State::Finished),
             ensures: matches!(self.state, State::Running),)]
    fn start(&mut self) {
        self.state = State::Running;
    }
}

#[spec(
    requires: x.is_finite(), ensures: output    + output == x,
)]
async fn async_half(x: f32) -> f32 {
    todo!()
}
