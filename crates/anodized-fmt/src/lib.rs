//! Anodized-fmt: A formatter for #[spec] annotations
//!
//! This library provides functionality to format #[spec] attributes in Rust code
//! while leaving all other code unchanged.

pub mod config;

// Comment-preserving formatting modules
mod format;
mod lexer;
mod spec_attr;
mod token_tree;

pub use config::{Config, ConfigError};
use format::format_spec_attribute;
use lexer::tokenize_file;
use ra_ap_rustc_lexer::TokenKind;
use spec_attr::SpecAttr;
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
    let use_crlf = detect_crlf(&tokens);
    let trees = token_trees(&tokens)?;
    let mut siblings = trees.as_slice();
    let mut parents = Vec::new();
    let mut indent = String::new();
    let mut at_line_start = true;

    if let [TokenTree::Leaf(bom), rest @ ..] = siblings
        && bom.text == "\u{feff}"
    {
        output.push_str(bom.text);
        siblings = rest;
    }

    loop {
        let Some((tree, rest)) = siblings.split_first() else {
            let Some((remaining, close)) = parents.pop() else {
                break;
            };
            output.push_str(close);
            at_line_start = false;
            siblings = remaining;
            continue;
        };
        if let TokenTree::Group(group) = tree {
            let tokens = tree.tokens();
            output.push_str(tokens[0].text);
            at_line_start = false;
            parents.push((rest, tokens[tokens.len() - 1].text));
            siblings = group.children();
            continue;
        }

        let (consumed, remaining, formatted) = if matches!(tree, TokenTree::Leaf(token) if token.kind == TokenKind::Pound)
            && let Some(next) = rest.iter().position(|tree| !tree.is_trivia())
            && let (candidate, remaining) = siblings.split_at(next + 2)
            && let Some(spec) = SpecAttr::from_tokens(candidate)
        {
            (
                candidate,
                remaining,
                format_spec_attribute(config, spec, &indent, use_crlf),
            )
        } else {
            (std::slice::from_ref(tree), rest, None)
        };
        siblings = remaining;
        if let Some(text) = &formatted {
            output.push_str(text);
        }
        for token in consumed.iter().flat_map(TokenTree::tokens) {
            let mut text = token.text;
            if let Some((_, last_line)) = text.rsplit_once(['\r', '\n']) {
                indent.clear();
                at_line_start = true;
                text = last_line;
            }
            if at_line_start {
                let len = text.find(|c| c != ' ' && c != '\t').unwrap_or(text.len());
                indent.push_str(&text[..len]);
                at_line_start = len == text.len();
            }
            if formatted.is_none() {
                output.push_str(token.text);
            }
        }
    }
    Ok(output)
}

/// Detect whether the source's first whitespace line break uses CRLF (`\r\n`).
fn detect_crlf(tokens: &[lexer::Token<&str>]) -> bool {
    let mut prev_ended_with_cr = false;
    for token in tokens {
        if token.kind == TokenKind::Whitespace
            && let Some(pos) = token.text.find('\n')
        {
            return if pos == 0 {
                prev_ended_with_cr
            } else {
                token.text.as_bytes()[pos - 1] == b'\r'
            };
        }
        prev_ended_with_cr = token.text.ends_with('\r');
    }
    false
}
