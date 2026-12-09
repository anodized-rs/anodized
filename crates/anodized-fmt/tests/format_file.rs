use anodized_fmt::{Config, format_file};
use pretty_assertions::assert_eq;

#[track_caller]
fn assert_formats_file(input: &str, expected: &str) {
    assert_formats_file_with_config(input, expected, &Config::default());
}

#[track_caller]
fn assert_formats_file_with_config(input: &str, expected: &str, config: &Config) {
    let formatted = format_file(input, config).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format_file(&formatted, config).unwrap(), formatted);
}

// Attribute discovery

#[test]
fn discovers_specs_on_items_methods_and_loops() {
    assert_formats_file(
        include_str!("../fixtures/change/items.in.rs"),
        include_str!("../fixtures/change/items.out.rs"),
    );
}

#[test]
fn formats_specs_in_macros_and_skips_lookalikes() {
    assert_formats_file(
        include_str!("../fixtures/change/macros.in.rs"),
        include_str!("../fixtures/change/macros.out.rs"),
    );
}

#[test]
fn rejects_mismatched_or_unclosed_delimiters() {
    for source in ["#[spec(requires: [x))] fn f() {}", "m!{", "fn f() {}]"] {
        assert!(format_file(source, &Config::default()).is_err(), "{source}");
    }
}

// Source preservation and indentation

#[test]
fn preserves_surrounding_code() {
    let source = include_str!("../fixtures/keep/surrounding_code.rs");
    assert_formats_file(source, source);
}

#[test]
fn uses_the_line_indent_when_an_attribute_follows_a_block_comment() {
    assert_formats_file(
        "/* first\n  */   #[spec(// keep\npure)]",
        "/* first\n  */   #[spec(\n      // keep\n      pure,\n  )]",
    );
}

#[test]
fn replaces_only_payload_bytes_and_preserves_indentation() {
    let config = Config {
        hard_tabs: true,
        ..Config::default()
    };
    let source = include_str!("../fixtures/keep/payload_bytes.rs");
    assert_formats_file_with_config(source, source, &config);
}

#[test]
fn compact_spec_respects_width_including_indent() {
    for (input, wrapped, hard_tabs) in [
        (
            include_str!("../fixtures/change/width_spaces.in.rs"),
            include_str!("../fixtures/change/width_spaces.out.rs"),
            false,
        ),
        (
            concat!(
                "mod demo {\n",
                "\t#[spec(requires: x > 0)]\n",
                "\tfn f(x: u8) {}\n",
                "}\n",
            ),
            concat!(
                "mod demo {\n",
                "\t#[spec(\n",
                "\t\trequires: x > 0,\n",
                "\t)]\n",
                "\tfn f(x: u8) {}\n",
                "}\n",
            ),
            true,
        ),
    ] {
        let mut config = Config {
            max_width: 28, // Width of the compact attribute, including its indentation.
            hard_tabs,
            ..Config::default()
        };
        assert_formats_file_with_config(input, input, &config);
        config.max_width -= 1;
        assert_formats_file_with_config(input, wrapped, &config);
    }
}

#[test]
fn indents_a_nested_attribute_and_preserves_its_multiline_literal() {
    assert_formats_file(
        include_str!("../fixtures/change/multiline_literal.in.rs"),
        include_str!("../fixtures/change/multiline_literal.out.rs"),
    );
}

#[test]
fn preserves_indentation_of_a_nested_comment_only_closure_list() {
    let input = include_str!("../fixtures/change/nested_comment_only_list.in.rs");
    let expected = include_str!("../fixtures/change/nested_comment_only_list.out.rs");
    assert_eq!(format_file(input, &Config::default()).unwrap(), expected);
}

#[test]
fn wrapped_closure_parameters_keep_tab_indentation_and_literal_contents() {
    let config = Config {
        max_width: 60,
        hard_tabs: true,
        ..Config::default()
    };
    let input = concat!(
        "mod example {\n",
        "\t#[spec(ensures: move |(first_component, second_component, third_component)| ",
        "[first_component == r#\"first\n\t  second\"#, check::<A,B>(third_component)])]\n",
        "\tfn f() {}\n",
        "}\n",
    );
    let expected = concat!(
        "mod example {\n",
        "\t#[spec(\n",
        "\t\tensures: move |(\n",
        "\t\t\tfirst_component,\n",
        "\t\t\tsecond_component,\n",
        "\t\t\tthird_component,\n",
        "\t\t)| [\n",
        "\t\t\tfirst_component\n",
        "\t\t\t\t== r#\"first\n\t  second\"#,\n",
        "\t\t\tcheck::<A, B>(third_component),\n",
        "\t\t],\n",
        "\t)]\n",
        "\tfn f() {}\n",
        "}\n",
    );
    assert_formats_file_with_config(input, expected, &config);
}

#[test]
fn a_comment_between_the_colon_and_closure_does_not_accumulate_blank_lines() {
    let input = "#[spec(ensures: /* contract */ |x| [x > 0])]\nfn f() {}\n";
    let config = Config::default();
    let once = format_file(input, &config).unwrap();
    let twice = format_file(&once, &config).unwrap();
    assert_eq!(twice, once);
}

#[test]
fn comments_are_scoped_to_their_spec_payload() {
    assert_formats_file(
        include_str!("../fixtures/change/comment_scope.in.rs"),
        include_str!("../fixtures/change/comment_scope.out.rs"),
    );
}

// Functions, traits, and methods

#[test]
fn formats_attributes_on_trait_methods() {
    assert_formats_file(
        include_str!("../fixtures/change/traits.in.rs"),
        include_str!("../fixtures/change/traits.out.rs"),
    );
}

#[test]
fn formats_attributes_in_an_impl_and_on_a_free_function() {
    assert_formats_file(
        include_str!("../fixtures/change/fns.in.rs"),
        include_str!("../fixtures/change/fns.out.rs"),
    );
}

#[test]
fn preserves_comments_across_functions_and_methods() {
    assert_formats_file(
        include_str!("../fixtures/change/comments.in.rs"),
        include_str!("../fixtures/change/comments.out.rs"),
    );
}
