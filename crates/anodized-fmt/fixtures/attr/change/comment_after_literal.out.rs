#[spec(
    requires: s.starts_with(
        r#"{
// literal text
/*"#,
    ),
    // Explain /* in the prefix
    ensures: true,
)]
