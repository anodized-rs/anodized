#[spec(maintains: true)]
struct S;

#[spec(maintains: true)]
enum E {}

#[spec]
trait T {
    #[spec(maintains: true)]
    fn f();
}

impl T for S {
    #[spec(maintains: true)]
    fn f() {}
}

unsafe extern "C" {
    #[spec(maintains: true)]
    fn external();
}

#[spec(maintains: true)]
fn f() {
    #[spec(maintains: true)]
    loop {
        break;
    }
    if !{
        #[spec(maintains: true)]
        fn inner() {}
        false
    } {}
}
