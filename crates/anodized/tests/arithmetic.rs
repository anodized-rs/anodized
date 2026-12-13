#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]

use anodized::arithmetic::nat;
use anodized::spec;

#[spec(
    requires: n > 0,
    ensures: |output| output == 1,
)]
pub fn collatz(n: nat) -> nat {
    let mut n = n;
    while n > 1 {
        n = f(&n);
    }
    n
}

fn f(n: &nat) -> nat {
    if n % 2u8 == 0 { n / 2u8 } else { 3u8 * n + 1u8 }
}
