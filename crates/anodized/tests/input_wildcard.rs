#![cfg_attr(anodized_charon, feature(register_tool))]
#![cfg_attr(anodized_charon, register_tool(charon))]

use anodized::spec;

#[spec(ensures: |output| output == input)]
fn free(_: String, input: u32, _: String) -> u32 {
    input
}

struct Type;

#[spec]
impl Type {
    #[spec(ensures: |output| output == input)]
    fn associated(_: String, input: u32, _: String) -> u32 {
        input
    }

    #[spec(ensures: |output| output == input)]
    fn method(&self, _: String, input: u32, _: String) -> u32 {
        input
    }
}

#[spec]
trait Trait {
    #[spec(ensures: |output| output == input)]
    fn required(_: String, input: u32, _: String) -> u32;

    #[spec(ensures: |output| output == input)]
    fn required_method(&self, _: String, input: u32, _: String) -> u32;

    #[spec(ensures: |output| output == input)]
    fn provided(_: String, input: u32, _: String) -> u32 {
        input
    }

    #[spec(ensures: |output| output == input)]
    fn provided_method(&self, _: String, input: u32, _: String) -> u32 {
        input
    }
}

#[spec]
impl Trait for Type {
    #[spec]
    fn required(_: String, input: u32, _: String) -> u32 {
        input
    }

    #[spec]
    fn required_method(&self, _: String, input: u32, _: String) -> u32 {
        input
    }
}

#[test]
fn wildcard_inputs() {
    free(String::new(), 42, String::new());
    Type::associated(String::new(), 42, String::new());
    Type.method(String::new(), 42, String::new());
    Type::required(String::new(), 42, String::new());
    Type.required_method(String::new(), 42, String::new());
    Type::provided(String::new(), 42, String::new());
    Type.provided_method(String::new(), 42, String::new());
}

#[cfg(anodized_try)]
#[test]
fn try_call_with_wildcard_inputs() {
    use anodized::result::try_call;

    assert!(try_call!(self::free(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type::associated(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type.method(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type::required(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type.required_method(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type::provided(String::new(), 42, String::new())).is_ok());
    assert!(try_call!(Type.provided_method(String::new(), 42, String::new())).is_ok());
}
