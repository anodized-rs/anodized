use std::ops::Range;

use ra_ap_rustc_lexer::TokenKind;

use crate::{formatter::rustfmt::SpecAttrTokens, token_tree::TokenTree};

pub(crate) struct SpecAttr<'a> {
    /// Bytes from the opening `#` through the closing `]`.
    pub range: Range<usize>,
    pub spec: SpecAttrTokens<'a, &'a str>,
}

pub(crate) fn collect_spec_attrs<'a>(trees: &'a [TokenTree<'a, &'a str>]) -> Vec<SpecAttr<'a>> {
    let mut attrs = Vec::new();
    let mut offset = 0;
    let mut levels = vec![trees];
    while let Some(siblings) = levels.last_mut() {
        let Some((tree, rest)) = siblings.split_first() else {
            levels.pop();
            // Return past the closing delimiter of the group we just visited.
            if !levels.is_empty() {
                offset += 1;
            }
            continue;
        };

        if matches!(tree, TokenTree::Leaf(token) if token.kind == TokenKind::Pound)
            && let Some(next) = rest.iter().position(|tree| !tree.is_trivia())
            && let (candidate, remaining) = siblings.split_at(next + 2)
            && let Some(spec) = SpecAttrTokens::from_tokens(candidate)
        {
            let start = offset;
            for token in candidate.iter().flat_map(TokenTree::tokens) {
                offset += token.text.len();
            }
            attrs.push(SpecAttr {
                range: start..offset,
                spec,
            });
            *siblings = remaining;
            continue;
        }

        *siblings = rest;
        match tree {
            TokenTree::Leaf(token) => offset += token.text.len(),
            TokenTree::Group(group) => {
                offset += 1;
                levels.push(group.children());
            }
        }
    }
    attrs
}
