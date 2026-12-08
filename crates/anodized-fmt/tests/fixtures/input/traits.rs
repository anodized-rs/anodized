use anodized::spec;

#[spec]
pub trait TestTrait {
    /// Returns a current value
    fn current(&self) -> i32;

    /// Has no default
    #[spec(
        requires: x > 0, captures:
                           old_val = self.current(),
        ensures: |output| output >     old_val,
    )]
    fn add_to(&self, x: i32) -> i32;

    /// Has a default
    #[spec( requires: x > 0,
        captures:  old_val = self . current(),
ensures: |output| output > old_val,
    )]
    fn mul_by(&self, x: i32) -> i32 {
        x * 2
    }
}
