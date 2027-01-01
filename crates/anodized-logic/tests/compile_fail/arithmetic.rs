use anodized_logic::arithmetic::{IntOperand, NatOperand, int, nat};

struct Custom;

impl IntOperand for Custom {}
impl NatOperand for Custom {}

fn main() {
    let _: int = Default::default();
    let _: nat = Default::default();
}
