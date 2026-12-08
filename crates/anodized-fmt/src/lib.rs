//! Anodized-fmt: A formatter for #[spec] annotations
//!
//! This library provides functionality to format #[spec] attributes in Rust code
//! while leaving all other code unchanged.

pub mod config;

// Comment-preserving formatting modules
mod lexer;
mod rustfmt;
mod token_tree;

pub use config::{Config, ConfigError};
use lexer::tokenize_file;
use ra_ap_rustc_lexer::TokenKind;
use rustfmt::{SpecAttrTokens, format_spec_attribute};
use token_tree::{TokenTree, token_trees};

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("Unmatched delimiter at byte {0}")]
    UnmatchedDelimiter(usize),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    ConfigError(#[from] ConfigError),

    #[error("TOML serialization error: {0}")]
    TomlSerError(#[from] toml::ser::Error),
}

pub type Result<T> = std::result::Result<T, FormatError>;

/// Check if a file's spec attributes are formatted according to the config.
pub fn check_file(source: &str, config: &Config) -> Result<bool> {
    Ok(format_file(source, config)? == source)
}

/// Format spec attributes and copy the surrounding source verbatim.
pub fn format_file(source: &str, config: &Config) -> Result<String> {
    let mut output = String::with_capacity(source.len());
    let tokens = tokenize_file(source);
    let trees = token_trees(&tokens)?;
    let mut siblings = trees.as_slice();
    let mut parents = Vec::new();
    let mut lines = source
        .strip_prefix('\u{feff}')
        .unwrap_or(source)
        .split(['\r', '\n'])
        .peekable();

    loop {
        let Some((tree, rest)) = siblings.split_first() else {
            let Some((remaining, close)) = parents.pop() else {
                break;
            };
            output.push_str(close);
            siblings = remaining;
            continue;
        };
        if let TokenTree::Group(group) = tree {
            let tokens = tree.tokens();
            output.push_str(tokens[0].text);
            parents.push((rest, tokens[tokens.len() - 1].text));
            siblings = group.children();
            continue;
        }

        let (consumed, remaining, formatted) = if matches!(tree, TokenTree::Leaf(token) if token.kind == TokenKind::Pound)
            && let Some(next) = rest.iter().position(|tree| !tree.is_trivia())
            && let (candidate, remaining) = siblings.split_at(next + 2)
            && let Some(spec) = SpecAttrTokens::from_tokens(candidate)
        {
            let line = lines.peek().unwrap();
            let indent = &line[..line.find(|c| c != ' ' && c != '\t').unwrap_or(line.len())];
            (
                candidate,
                remaining,
                format_spec_attribute(config, spec, indent),
            )
        } else {
            (std::slice::from_ref(tree), rest, None)
        };
        siblings = remaining;
        if let Some(text) = &formatted {
            output.push_str(text);
        }
        for token in consumed.iter().flat_map(TokenTree::tokens) {
            if formatted.is_none() {
                output.push_str(token.text);
            }
            // Follow the original lines even when formatting changed their layout.
            for _ in token.text.matches(['\r', '\n']) {
                lines.next();
            }
        }
    }
    Ok(output)
}
