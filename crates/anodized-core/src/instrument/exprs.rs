use proc_macro2::{Group, Spacing, TokenStream, TokenTree};
use syn::{
    Expr, ExprPath, Ident,
    visit_mut::{self, VisitMut},
};

pub(super) fn rename_receiver(expr: &Expr, replacement: &Ident) -> Expr {
    let mut expr = expr.clone();
    ReceiverRenamer(replacement).visit_expr_mut(&mut expr);
    expr
}

struct ReceiverRenamer<'a>(&'a Ident);

impl VisitMut for ReceiverRenamer<'_> {
    fn visit_expr_path_mut(&mut self, path: &mut ExprPath) {
        if path.path.is_ident("self") {
            path.path = self.0.clone().into();
        } else {
            visit_mut::visit_expr_path_mut(self, path);
        }
    }

    // A method declared inside a capture block has its own receiver.
    fn visit_item_mut(&mut self, _: &mut syn::Item) {}

    // Macro arguments are token trees. Preserve module paths such as self::Type.
    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        mac.tokens = self.rename_macro_args(mac.tokens.clone());
    }
}

impl ReceiverRenamer<'_> {
    fn rename_macro_args(&self, tokens: TokenStream) -> TokenStream {
        let mut tokens = tokens.into_iter().peekable();
        let mut result = TokenStream::new();
        while let Some(token) = tokens.next() {
            let token = match token {
                TokenTree::Ident(ident) if ident == "self" => {
                    if matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Joint)
                    {
                        TokenTree::Ident(ident)
                    } else {
                        TokenTree::Ident(self.0.clone())
                    }
                }
                TokenTree::Group(group) => {
                    let mut renamed =
                        Group::new(group.delimiter(), self.rename_macro_args(group.stream()));
                    renamed.set_span(group.span());
                    TokenTree::Group(renamed)
                }
                other => other,
            };
            result.extend([token]);
        }
        result
    }
}
