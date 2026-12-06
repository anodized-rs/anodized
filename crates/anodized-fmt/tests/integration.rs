use anodized_fmt::{Config, format_file};
use pretty_assertions::assert_eq;

#[test]
fn test_format_simple_function() {
    let input = include_str!("fixtures/input/simple_function.rs");
    let expected = include_str!("fixtures/expected/simple_function.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_complex_spec() {
    let input = include_str!("fixtures/input/complex_spec.rs");
    let expected = include_str!("fixtures/expected/complex_spec.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_matches_and_functions() {
    let input = include_str!("fixtures/input/matches_and_functions.rs");
    let expected = include_str!("fixtures/expected/matches_and_functions.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_basic_traits() {
    let input = include_str!("fixtures/input/basic_traits.rs");
    let expected = include_str!("fixtures/expected/basic_traits.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_binds() {
    let input = include_str!("fixtures/input/with_binds.rs");
    let expected = include_str!("fixtures/expected/with_binds.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_capture_patterns() {
    let input = include_str!("fixtures/input/capture_patterns.rs");
    let expected = include_str!("fixtures/expected/capture_patterns.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_with_comments() {
    let input = include_str!("fixtures/input/with_comments.rs");
    let expected = include_str!("fixtures/expected/with_comments.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_array_comments() {
    let input = include_str!("fixtures/input/array_comments.rs");
    let expected = include_str!("fixtures/expected/array_comments.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn preserve_single_item_array() {
    let input = "#[spec(requires: [\n// positive\nx > 0])]\nfn f(x: i32) {}";
    let expected = "#[spec(
    requires: [
        // positive
        x > 0,
    ],
)]
fn f(x: i32) {}";
    assert_eq!(format_file(input, &Config::default()).unwrap(), expected);
}

#[test]
fn test_skipped_formatting() {
    let input = include_str!("fixtures/input/skipped_formatting.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, input);
}

#[test]
fn test_format_closure_values() {
    let input = include_str!("fixtures/input/closure_values.rs");
    let expected = include_str!("fixtures/expected/closure_values.rs");

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    assert_eq!(formatted, expected);
}

#[test]
fn test_format_is_idempotent() {
    let inputs = [
        include_str!("fixtures/input/simple_function.rs"),
        include_str!("fixtures/input/array_comments.rs"),
        include_str!("fixtures/input/with_comments.rs"),
        include_str!("fixtures/input/closure_values.rs"),
    ];
    let config = Config::default();
    for input in inputs {
        let formatted1 = format_file(input, &config).expect("Failed to format first time");
        let formatted2 = format_file(&formatted1, &config).expect("Failed to format second time");
        assert_eq!(formatted1, formatted2, "Formatting should be idempotent");
    }
}

#[test]
fn test_format_preserves_other_code() {
    let input = r#"
        // Some comment
        use anodized::spec;

        const VALUE: i32 = 42;

        #[spec(requires: x > 0)]
        fn foo(x: i32) -> i32 {
            x + VALUE
        }

        #[derive(Debug)]
        struct MyStruct {
            field: i32,
        }
        "#;

    let config = Config::default();
    let formatted = format_file(input, &config).expect("Failed to format");

    // Check that other code is preserved
    assert!(formatted.contains("// Some comment"));
    assert!(formatted.contains("const VALUE: i32 = 42;"));
    assert!(formatted.contains("#[derive(Debug)]"));
    assert!(formatted.contains("struct MyStruct"));
}

#[test]
fn test_compact_single_field_and_qualifier_only_specs() {
    let input = "\
#[spec(
    requires: x > 0,
)]
fn f(x: u8) { }
#[spec(ensures: |output| output == 1)]
fn g() -> u8 { 1 }
#[spec(
    infallible,
    deterministic,
)]
fn h() { }\n";
    let expected = "\
#[spec(requires: x > 0)]
fn f(x: u8) { }
#[spec(ensures: |output| output == 1)]
fn g() -> u8 { 1 }
#[spec(infallible, deterministic)]
fn h() { }\n";
    let config = Config::default();
    let formatted = format_file(input, &config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn test_blank_lines_and_bare_comments() {
    let config = Config::default();
    let cases = [
        (
            "#[spec(\n \t\nrequires: true,\n)]",
            "#[spec(requires: true)]",
        ),
        (
            "#[spec(\n//\nrequires:true,\n)]",
            "#[spec(\n    //\n    requires: true,\n)]",
        ),
        (
            "#[spec(requires: [\n//\ntrue])]",
            "#[spec(\n    requires: [\n        //\n        true,\n    ],\n)]",
        ),
        (
            "#[spec(\n    requires: true,\n    //\n)]",
            "#[spec(\n    requires: true,\n    //\n)]",
        ),
    ];
    for (input, expected) in cases {
        let input = format!("{input}\nfn f() {{}}\n");
        let expected = format!("{expected}\nfn f() {{}}\n");
        let formatted = format_file(&input, &config).unwrap();
        assert_eq!(formatted, expected);
        assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
    }
}

#[test]
fn test_compact_spec_respects_width_including_indent() {
    let attr = "    #[spec(requires: x > 0)]";
    let input = format!("mod demo {{\n{attr}\n    fn f(x: u8) {{}}\n}}\n");
    let mut config = Config {
        max_width: attr.len(),
        ..Config::default()
    };
    assert_eq!(format_file(&input, &config).unwrap(), input);

    config.max_width -= 1;
    let formatted = format_file(&input, &config).unwrap();
    assert!(formatted.contains("    #[spec(\n        requires: x > 0,\n    )]"));
    assert_eq!(format_file(&formatted, &config).unwrap(), formatted);
}

#[test]
fn test_comments_and_conditional_fields_prevent_compaction() {
    let input = "\
#[spec(
    // Explain why this is necessary.
    requires: x > 0,
)]
fn f(x: u8) {}
#[spec(
    #[cfg(unix)]
    requires: x > 0,
)]
fn g(x: u8) {}
#[spec(requires: x > 0, // Keep this comment.
)]
fn h(x: u8) {}
#[spec(requires: /* Explain the threshold. */ x > 0)]
fn i(x: u8) {}\n";
    assert_eq!(format_file(input, &Config::default()).unwrap(), input);
}
