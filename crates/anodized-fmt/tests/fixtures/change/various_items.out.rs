#!/usr/bin/env script #[spec(pure ,total)]
#![other(#[spec(requires: true)])]
// #[spec(pure ,total)]
/* /* nested */ #[spec(pure ,total)] */
const S: &str = "#[spec(pure ,total)]";
const B: &[u8] = br#"#[spec(pure ,total)]"#;
macro_rules! m {
    () => {
        #[spec(requires: true)]
        fn generated() {}
    };
}
macro newer() {
    #[spec(requires: true)]
    fn generated() {}
}
mod demo {
    m! { nested!([#[spec(requires: true)]]) }
    path::m!(#[spec(requires: true)]);
    m![#[spec(requires: true)]];
}
#[other(#[spec(requires: true)])]
#[other::spec(pure, total)]
#[spec]
#[spec(malformed: )]
#[spec(requires: true)]
fn f() {
    #[spec(maintains: true)]
    loop {
        break;
    }
}
