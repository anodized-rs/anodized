// #[cfg_attr(feature="specs",spec(requires:true))]
const S: &str = r#"#[cfg_attr(feature="specs",spec(requires:true))]"#;
#[other(spec(requires:true))]
#[cfg_attr(spec(requires:true), other::spec(requires:true))]
#[cfg_attr(feature="specs", other(spec(requires:true)))]
fn not_a_spec() {
    some_macro!(spec(requires:true));
    cfg_attr!(feature="specs",spec(requires:true));
}
