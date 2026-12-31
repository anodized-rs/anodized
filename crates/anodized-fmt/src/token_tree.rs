use ra_ap_rustc_lexer::TokenKind;

use crate::{FormatError, Result, lexer::Token};

pub(crate) enum TokenTree<'a, S> {
    Leaf(&'a Token<S>),
    Group(Group<'a, S>),
}

pub(crate) struct Group<'a, S> {
    tokens: &'a [Token<S>],
    children: Vec<TokenTree<'a, S>>,
}

impl<'a, S> TokenTree<'a, S> {
    pub(crate) fn tokens(&self) -> &'a [Token<S>] {
        match self {
            Self::Leaf(token) => std::slice::from_ref(*token),
            Self::Group(group) => group.tokens,
        }
    }

    pub(crate) fn is_trivia(&self) -> bool {
        matches!(self, Self::Leaf(token) if token.is_trivia())
    }
}

impl<'a, S> Group<'a, S> {
    pub(crate) fn delimiter(&self) -> TokenKind {
        self.tokens[0].kind
    }

    pub(crate) fn children(&self) -> &[TokenTree<'a, S>] {
        &self.children
    }

    pub(crate) fn interior(&self) -> &'a [Token<S>] {
        &self.tokens[1..self.tokens.len() - 1]
    }
}

impl<S> Drop for Group<'_, S> {
    fn drop(&mut self) {
        // Release deeply nested groups using the same bounded call stack as construction.
        while let Some(tree) = self.children.pop() {
            if let TokenTree::Group(mut group) = tree {
                self.children.append(&mut group.children);
            }
        }
    }
}

/// Group matching delimiters and keep all other tokens, including trivia, as leaves.
pub(crate) fn token_trees<S: AsRef<str>>(tokens: &[Token<S>]) -> Result<Vec<TokenTree<'_, S>>> {
    use TokenKind::*;

    let mut trees = Vec::new();
    let mut parents = Vec::new();
    let mut offset = 0;
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            OpenParen | OpenBracket | OpenBrace => {
                parents.push((index, offset, std::mem::take(&mut trees)));
            }
            CloseParen | CloseBracket | CloseBrace => {
                let Some((open, _, mut siblings)) = parents.pop() else {
                    return Err(FormatError::UnmatchedDelimiter(offset));
                };
                if !matches!(
                    (tokens[open].kind, token.kind),
                    (OpenParen, CloseParen) | (OpenBracket, CloseBracket) | (OpenBrace, CloseBrace)
                ) {
                    return Err(FormatError::UnmatchedDelimiter(offset));
                }
                siblings.push(TokenTree::Group(Group {
                    tokens: &tokens[open..=index],
                    children: trees,
                }));
                trees = siblings;
            }
            _ => trees.push(TokenTree::Leaf(token)),
        }
        offset += token.text.as_ref().len();
    }
    if let Some((_, open_offset, _)) = parents.last() {
        return Err(FormatError::UnmatchedDelimiter(*open_offset));
    }
    Ok(trees)
}
