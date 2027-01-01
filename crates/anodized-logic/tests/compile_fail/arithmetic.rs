use anodized_logic::arithmetic::{IntOperand, NatOperand, int, nat};

struct Custom;

impl IntOperand for Custom {}
impl NatOperand for Custom {}

fn conversions(i: impl IntOperand, n: impl NatOperand) {
    let _ = i.as_int();
    let _ = n.as_nat();
}

fn main() {
    let _: int = Default::default();
    let _: nat = Default::default();
}
