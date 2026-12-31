use ra_ap_rustc_lexer::TokenKind;

use crate::{
    lexer::Token,
    token_tree::{Group, TokenTree},
};

/// Represents the most generic form of a `spec` attribute's syntax.
///
///   TOKENS: `#` /*1*/ `[` /*2*/ `spec` /*3*/ `(` FIELDS `)` /*4*/ `]`
pub(crate) struct SpecAttr<'a, S> {
    pub hash: Token<S>,
    pub trivia_1: &'a [TokenTree<'a, S>],
    pub left_brack: Token<S>,
    pub trivia_2: &'a [TokenTree<'a, S>],
    pub spec: Token<S>,
    pub trivia_3: &'a [TokenTree<'a, S>],
    /// The complete payload group, including delimiters and trivia.
    pub fields: &'a Group<'a, S>,
    pub trivia_4: &'a [TokenTree<'a, S>],
    pub right_brack: Token<S>,
}

pub(crate) struct TokenMapping<S> {
    pub hash: TokenKind,
    pub left_brack: TokenKind,
    pub spec_ident: S,
    pub left_paren: TokenKind,
    pub right_paren: TokenKind,
    pub right_brack: TokenKind,
}

impl TokenMapping<&'static str> {
    const IDENTITY: Self = Self {
        hash: TokenKind::Pound,
        left_brack: TokenKind::OpenBracket,
        spec_ident: "spec",
        left_paren: TokenKind::OpenParen,
        right_paren: TokenKind::CloseParen,
        right_brack: TokenKind::CloseBracket,
    };

    pub(crate) const ENCODED: Self = Self {
        hash: TokenKind::And,
        left_brack: TokenKind::OpenParen,
        spec_ident: "S",
        left_paren: TokenKind::OpenBrace,
        right_paren: TokenKind::CloseBrace,
        right_brack: TokenKind::CloseParen,
    };
}

impl<'a, 'src> SpecAttr<'a, &'src str> {
    /// Match one complete `#[spec(...)]` and borrow its payload group and trivia.
    pub(crate) fn from_tokens(trees: &'a [TokenTree<'a, &'src str>]) -> Option<Self> {
        if trees.first()?.is_trivia() || trees.last()?.is_trivia() {
            return None;
        }
        Self::from_tokens_opt(trees, TokenMapping::IDENTITY)
    }

    /// Match the mapped wrapper and return `#[spec(...)]` tokens with borrowed fields and trivia.
    pub(crate) fn from_tokens_opt(
        trees: &'a [TokenTree<'a, &'src str>],
        mapping: TokenMapping<&str>,
    ) -> Option<Self> {
        let (prefix_index, bracket) = pair_indices(trees)?;
        let (TokenTree::Leaf(prefix), TokenTree::Group(wrapper)) =
            (&trees[prefix_index], &trees[bracket])
        else {
            return None;
        };
        let inner = wrapper.children();
        let (spec, fields) = pair_indices(inner)?;
        let (TokenTree::Leaf(ident), TokenTree::Group(payload)) = (&inner[spec], &inner[fields])
        else {
            return None;
        };
        if prefix.kind != mapping.hash
            || wrapper.delimiter() != mapping.left_brack
            || trees[bracket].tokens().last()?.kind != mapping.right_brack
            || ident.kind != TokenKind::Ident
            || ident.text != mapping.spec_ident
            || payload.delimiter() != mapping.left_paren
            || inner[fields].tokens().last()?.kind != mapping.right_paren
        {
            return None;
        }

        let token = |kind, text| Token { kind, text };
        Some(Self {
            hash: token(TokenKind::Pound, "#"),
            trivia_1: &trees[prefix_index + 1..bracket],
            left_brack: token(TokenKind::OpenBracket, "["),
            trivia_2: &inner[..spec],
            spec: token(TokenKind::Ident, "spec"),
            trivia_3: &inner[spec + 1..fields],
            fields: payload,
            trivia_4: &inner[fields + 1..],
            right_brack: token(TokenKind::CloseBracket, "]"),
        })
    }
}

fn pair_indices<S>(trees: &[TokenTree<S>]) -> Option<(usize, usize)> {
    let mut indices = (0..trees.len()).filter(|&i| !trees[i].is_trivia());
    let pair = (indices.next()?, indices.next()?);
    indices.next().is_none().then_some(pair)
}
