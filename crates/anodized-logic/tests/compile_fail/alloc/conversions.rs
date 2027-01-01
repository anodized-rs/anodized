use anodized_logic::arithmetic::{IntOperand, NatOperand};

fn conversions(i: impl IntOperand, n: impl NatOperand) {
    let _ = i.as_int();
    let _ = n.as_nat();
}

fn main() {}
