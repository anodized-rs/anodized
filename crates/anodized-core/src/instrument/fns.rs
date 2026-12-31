#[cfg(test)]
#[path = "fns_tests.rs"]
mod fns_tests;

use quote::{ToTokens, format_ident};
use syn::{
    Attribute, Block, Expr, Ident, Meta, Pat, Path, ReturnType, Signature, Stmt, Type,
    parse::{Parse, Result},
    parse_quote, parse_quote_spanned,
    spanned::Spanned,
};

use crate::{
    Capture, Condition, FnSpec, InputSpec, PostCondition,
    instrument::{CheckSettings, Mode, SpecEncoding, exprs::rename_receiver, patterns::TamePat},
    qualifiers::FnQualifiers,
};

impl Mode {
    pub fn instrument_fn(&self, spec: &FnSpec, sig: &Signature, body: &mut Block) -> Result<()> {
        self.instrument_loops_in_fn_body(body)?;

        let Mode::Dynamic(check_config) = self else {
            return Ok(());
        };

        // Instrument the function.
        check_config.instrument_fn_sig_and_body(spec, sig, body)?;

        Ok(())
    }

    /// Build the sibling `fn` to embed the precondition of a function or method.
    pub fn build_requires_fn<F: Parse>(&self, spec: &FnSpec, sig: &Signature) -> F {
        let mut requires_sig = sig.clone();
        requires_sig.ident = format_ident!("__anodized_fn_requires_{}", sig.ident);
        requires_sig.output = parse_quote!(-> bool);

        let maybe_charon_attr = self.charon_contract_attr("precondition", &sig.ident);
        let body =
            Self::build_precondition_fn_body(&spec.input_specs, &spec.requires, &spec.maintains);

        parse_quote! {
            #[doc(hidden)]
            #[allow(warnings)]
            #maybe_charon_attr
            #requires_sig #body
        }
    }

    /// Build the sibling `fn` to embed the postcondition of a function or method.
    pub fn build_ensures_fn<F: Parse>(&self, spec: &FnSpec, sig: &Signature) -> F {
        let mut ensures_sig = sig.clone();
        ensures_sig.ident = format_ident!("__anodized_fn_ensures_{}", sig.ident);
        let input_types = sig.inputs.iter().map(|arg| match arg {
            syn::FnArg::Receiver(receiver) => &receiver.ty,
            syn::FnArg::Typed(input) => &input.ty,
        });
        ensures_sig
            .inputs
            .push(parse_quote!(__anodized_inputs: (#(#input_types,)*)));
        let output_binder = match &sig.output {
            ReturnType::Type(_, ty) => parse_quote!(__anodized_output: #ty),
            ReturnType::Default => parse_quote!(__anodized_output: ()),
        };
        ensures_sig.inputs.push(output_binder);
        ensures_sig.output = parse_quote!(-> bool);

        let maybe_charon_attr = self.charon_contract_attr("postcondition", &sig.ident);
        let body = Self::build_postcondition_fn_body(
            &spec.input_specs,
            spec.output_spec_flag.then_some(&sig.output),
            &spec.maintains,
            &spec.captures,
            &spec.ensures,
        );

        parse_quote! {
            #[doc(hidden)]
            #[allow(warnings)]
            #maybe_charon_attr
            #ensures_sig #body
        }
    }

    fn charon_contract_attr(&self, kind: &str, fn_ident: &Ident) -> Option<Attribute> {
        if let Self::Static(SpecEncoding::Charon) = self {
            let name = syn::LitStr::new(&fn_ident.to_string(), fn_ident.span());
            Some(parse_quote!(#[charon::contract(kind = #kind, for = #name)]))
        } else {
            None
        }
    }

    pub fn build_qualifier_const_item<SomeConstItem: Parse>(
        attrs: &[Attribute],
        prefix: &str,
        qualifiers: FnQualifiers,
        fn_ident: &Ident,
    ) -> SomeConstItem {
        let qualifier_bits = qualifiers.bits();
        let name: Ident = syn::Ident::new(&format!("{}_{}", prefix, fn_ident), fn_ident.span());
        parse_quote! {
            #(#attrs)*
            const #name: u32 = #qualifier_bits;
        }
    }

    pub fn build_qualifier_check_stmt(
        fn_ident: &Ident,
        impl_type: &Type,
        trait_path: &Path,
    ) -> Stmt {
        let impl_const_name = Ident::new(
            &format!("__anodized_fn_qualifiers_{}", fn_ident),
            fn_ident.span(),
        );

        let trait_const_name = Ident::new(
            &format!("__anodized_fn_qualifiers_trait_{}", fn_ident),
            fn_ident.span(),
        );

        let message = format!(
            "the qualifiers on the impl `{}::{fn_ident}` cannot be weaker than the qualifiers on the trait `{}::{fn_ident}`",
            impl_type.to_token_stream(),
            trait_path.to_token_stream(),
        );

        parse_quote! {
            const {
                assert!(
                    Self::#impl_const_name == Self::#trait_const_name | Self::#impl_const_name,
                    #message,
                );
            };
        }
    }

    pub fn build_precondition_fn_body(
        input_specs: &[InputSpec],
        requires: &[Condition],
        maintains: &[Condition],
    ) -> Block {
        let mut stmts: Vec<Stmt> = vec![];
        emit_precondition_checks(
            input_specs,
            requires,
            maintains,
            &mut stmts,
            |eval, _, _, _| eval.clone(),
        );
        parse_quote! {
            {
                #(#stmts)*
                __anodized_pre
            }
        }
    }

    pub fn build_postcondition_fn_body(
        input_specs: &[InputSpec],
        output_spec: Option<&ReturnType>,
        maintains: &[Condition],
        captures: &[Capture],
        ensures: &[PostCondition],
    ) -> Block {
        let mut stmts: Vec<Stmt> = vec![];

        if !captures.is_empty() {
            let mut inputs: Vec<_> = input_specs.iter().map(|input| &input.name).collect();
            let entry_self = Ident::new("__anodized_self", proc_macro2::Span::mixed_site());

            let has_receiver = matches!(inputs.first(), Some(name) if *name == "self");
            if has_receiver {
                inputs[0] = &entry_self;
            }

            let patterns = captures.iter().map(|capture| &capture.pat);
            let values = captures.iter().map(|capture| {
                if has_receiver {
                    build_capture_eval(&rename_receiver(&capture.expr, &entry_self))
                } else {
                    build_capture_eval(&capture.expr)
                }
            });

            stmts.push(parse_quote! {
                let (#(#patterns,)*) = {
                    let (#(#inputs,)*) = __anodized_inputs;
                    (#(#values,)*)
                };
            });
        }

        emit_postcondition_checks(
            input_specs,
            output_spec,
            maintains,
            ensures,
            &mut stmts,
            |eval, _, _, _| eval.clone(),
        );

        parse_quote! {
            {
                #(#stmts)*
                __anodized_post
            }
        }
    }
}

impl CheckSettings {
    fn instrument_fn_sig_and_body(
        &self,
        spec: &FnSpec,
        sig: &Signature,
        body: &mut Block,
    ) -> Result<()> {
        let (output_expr, precond_fail_action, postcond_fail_action) =
            if let Some(ref panic_settings) = self.does_panic
                && panic_settings.has_try_fn
            {
                (
                    parse_quote! { Ok(__anodized_output) },
                    Some(parse_quote! { return ::anodized::result::pre_err(); }),
                    Some(parse_quote! { return ::anodized::result::post_err(__anodized_output); }),
                )
            } else {
                (
                    parse_quote! { __anodized_output },
                    self.build_fail_action("precondition failed"),
                    self.build_fail_action("postcondition failed"),
                )
            };

        let mut stmts: Vec<Stmt> = vec![];

        // Generate precondition checks.
        emit_precondition_checks(
            &spec.input_specs,
            &spec.requires,
            &spec.maintains,
            &mut stmts,
            |eval, cfg, msg, repr| self.instrument_cond_eval(eval, cfg, msg, repr),
        );
        stmts.push(parse_quote! {
            if !__anodized_pre {
                #precond_fail_action
            }
        });

        // Generate the binding for captures and the return value.
        //
        // Without a runtime failure action, capture expressions stay inert like the
        // conditions. They sit in a branch that never runs, ahead of the body where the
        // inputs they read are still alive, and the exit checks that use them sit in
        // such a branch after it.
        let runtime_checks_active = self.does_print || self.does_panic.is_some();
        let inert_captures = !runtime_checks_active && !spec.captures.is_empty();
        let return_type = &sig.output;
        let output_eval: Expr = if sig.asyncness.is_some() {
            parse_quote! {
                ::anodized::__::eval_once(async || #return_type #body).await
            }
        } else {
            parse_quote! {
                ::anodized::__::eval_once(|| #return_type #body)
            }
        };
        emit_captures_and_output_binding(&spec.captures, output_eval, &mut stmts, inert_captures);

        // Generate postcondition checks.
        let mut exit_stmts: Vec<Stmt> = vec![];
        emit_postcondition_checks(
            &spec.input_specs,
            spec.output_spec_flag.then_some(return_type),
            &spec.maintains,
            &spec.ensures,
            &mut exit_stmts,
            |eval, cfg, msg, repr| self.instrument_cond_eval(eval, cfg, msg, repr),
        );
        exit_stmts.push(parse_quote! {
            if !__anodized_post {
                #postcond_fail_action
            }
        });
        if inert_captures {
            let patterns = spec.captures.iter().map(|capture| &capture.pat);
            stmts.push(parse_quote! {
                if false {
                    if let Some((#(#patterns,)*)) = __anodized_captures {
                        #(#exit_stmts)*
                        return __anodized_output;
                    }
                }
            });
        } else {
            stmts.extend(exit_stmts);
        }

        stmts.push(Stmt::Expr(output_expr, None));

        *body = Block {
            brace_token: body.brace_token,
            stmts,
        };

        Ok(())
    }

    fn instrument_cond_eval(
        &self,
        cond: &Expr,
        cfg: &Option<Meta>,
        msg: &str,
        repr: &Expr,
    ) -> Expr {
        let span = cond.span();

        let guard: Option<Expr> = if self.does_print || self.does_panic.is_some() {
            cfg.as_ref().map(|meta| parse_quote! { !cfg!(#meta) })
        } else {
            Some(parse_quote! { true })
        };

        let printer: Option<Expr> = if self.does_print {
            let repr_str = repr.to_token_stream().to_string();
            Some(parse_quote! { eprintln!(#msg, #repr_str) != () })
        } else {
            None
        };

        let maybe_exprs = [guard.as_ref(), Some(cond), printer.as_ref()];
        let exprs = maybe_exprs.iter().flatten();

        if exprs.clone().count() > 1 {
            parse_quote_spanned! { span => ( #(#exprs)||* ) }
        } else {
            parse_quote_spanned! { span => #(#exprs)||* }
        }
    }

    fn build_fail_action(&self, message: &str) -> Option<Stmt> {
        self.does_panic
            .as_ref()
            .map(|_| parse_quote! { panic!(#message); })
    }
}

trait FnInstrumentEval: Fn(&Expr, &Option<Meta>, &str, &Expr) -> Expr {}
impl<F: Fn(&Expr, &Option<Meta>, &str, &Expr) -> Expr> FnInstrumentEval for F {}

fn emit_precondition_checks(
    input_specs: &[InputSpec],
    requires: &[Condition],
    maintains: &[Condition],
    statements: &mut Vec<Stmt>,
    instrument_eval: impl FnInstrumentEval,
) {
    statements.push(parse_quote! {
        let __anodized_pre = true;
    });

    // Enforce type specs of inputs.

    for input in input_specs.iter().filter(|input| input.flags.on_entry()) {
        let ident = &input.name;
        let message = format!("precondition failed: type spec of `{ident}`, `{{}}`");
        let expr = parse_quote! {
            ::anodized::__::eval_type_spec(&#ident)
        };
        let instrumented_eval = instrument_eval(&expr, &None, &message, &expr);
        let check = build_precond_check(&instrumented_eval);
        statements.push(check);
    }

    for precondition in requires {
        let eval = build_cond_eval(&precondition.expr);
        let instrumented_eval = instrument_eval(
            &eval,
            &precondition.cfg,
            "precondition failed: {}",
            &precondition.expr,
        );
        let check = build_precond_check(&instrumented_eval);
        statements.push(check);
    }

    for preinvariant in maintains {
        let eval = build_cond_eval(&preinvariant.expr);
        let instrumented_eval = instrument_eval(
            &eval,
            &preinvariant.cfg,
            "preinvariant failed: {}",
            &preinvariant.expr,
        );
        let check = build_precond_check(&instrumented_eval);
        statements.push(check);
    }
}

/// Bind the return value to `__anodized_output`, and the captures when `inert` is off.
///
/// With `inert` on, the capture expressions stay ahead of the body evaluation, where the inputs
/// they read are still alive, but in a branch that never runs: they are bound to
/// `__anodized_captures` as an `Option` that is always `None` at run time.
fn emit_captures_and_output_binding(
    captures: &[Capture],
    output_eval: Expr,
    statements: &mut Vec<Stmt>,
    inert: bool,
) {
    let mut patterns = vec![];
    let mut values = vec![];

    for capture in captures {
        patterns.push(capture.pat.clone());
        let capture_eval = build_capture_eval(&capture.expr);
        values.push(capture_eval);
    }

    let output_ident = Pat::Path(parse_quote! { __anodized_output });
    let binding = if inert {
        parse_quote! {
            let (__anodized_captures, #output_ident) = (
                if false { Some((#(#values,)*)) } else { None },
                #output_eval,
            );
        }
    } else {
        patterns.push(output_ident);
        values.push(output_eval);
        if patterns.len() > 1 {
            parse_quote! { let (#(#patterns,)*) = (#(#values,)*); }
        } else {
            parse_quote! { let #(#patterns)* = #(#values)*; }
        }
    };

    statements.push(binding);
}

fn emit_postcondition_checks(
    input_specs: &[InputSpec],
    output_spec: Option<&ReturnType>,
    maintains: &[Condition],
    ensures: &[PostCondition],
    statements: &mut Vec<Stmt>,
    instrument_eval: impl FnInstrumentEval,
) {
    statements.push(parse_quote! {
        let __anodized_post = true;
    });

    if output_spec.is_some() {
        let expr = parse_quote! {
            ::anodized::__::eval_type_spec(&__anodized_output)
        };
        let instrumented_eval = instrument_eval(
            &expr,
            &None,
            "postcondition failed: type spec of output, `{}`",
            &expr,
        );
        statements.push(build_postcond_check(&None, &instrumented_eval));
    }

    // Enforce type specs of inputs on exit.

    for input in input_specs.iter().filter(|input| input.flags.on_exit()) {
        let ident = &input.name;
        let message = format!("postcondition failed: type spec of `{ident}`, `{{}}`");
        let expr = parse_quote! {
            ::anodized::__::eval_type_spec(&#ident)
        };
        let instrumented_eval = instrument_eval(&expr, &None, &message, &expr);
        let check = build_postcond_check(&None, &instrumented_eval);
        statements.push(check);
    }

    for postinvariant in maintains {
        let eval = build_cond_eval(&postinvariant.expr);
        let instrumented_eval = instrument_eval(
            &eval,
            &postinvariant.cfg,
            "postinvariant failed: {}",
            &postinvariant.expr,
        );
        let check = build_postcond_check(&None, &instrumented_eval);
        statements.push(check);
    }

    for postcondition in ensures {
        let eval = build_cond_eval(&postcondition.expr);
        let instrumented_eval = instrument_eval(
            &eval,
            &postcondition.cfg,
            "postcondition failed: {}",
            &postcondition.expr,
        );
        let check = build_postcond_check(&postcondition.pat, &instrumented_eval);
        statements.push(check);
    }
}

fn build_cond_eval(expr: &Expr) -> Expr {
    let span = expr.span();
    parse_quote_spanned! { span => ::anodized::__::eval::<bool>(|| #expr) }
}

fn build_capture_eval(expr: &Expr) -> Expr {
    parse_quote! { ::anodized::__::eval(|| #expr) }
}

fn build_precond_check(expr: &Expr) -> Stmt {
    parse_quote! {
        let __anodized_pre = __anodized_pre && #expr;
    }
}

fn build_postcond_check(tame_pat: &Option<TamePat>, expr: &Expr) -> Stmt {
    match tame_pat {
        Some(TamePat::Borrowing(brw_pat)) => {
            parse_quote! {
                let (__anodized_post, __anodized_output) = ::anodized::__::apply_keep(
                    |__anodized_output| {
                        ::anodized::__::coerce_input(
                            #[allow(unused)] |#brw_pat| (), &__anodized_output);
                        let #brw_pat = __anodized_output else { unreachable!() };
                        (__anodized_post && #expr, __anodized_output)
                    },
                    __anodized_output,
                );
            }
        }
        Some(TamePat::Invertible(inv_pat, inv_expr)) => {
            parse_quote! {
                let (__anodized_post, __anodized_output) = ::anodized::__::apply_keep(
                    |#inv_pat| (__anodized_post && #expr, #inv_expr),
                    __anodized_output,
                );
            }
        }
        None => {
            parse_quote! {
                let __anodized_post = __anodized_post && #expr;
            }
        }
    }
}

pub(crate) fn make_try_fn_ident(ident: &Ident) -> Ident {
    Ident::new(&format!("__anodized_fn_try_{ident}"), ident.span())
}

pub fn make_try_call(mut expr: Expr) -> Result<Expr> {
    match &mut expr {
        Expr::Call(fn_call) => {
            if let Expr::Path(path) = fn_call.func.as_mut()
                && (path.qself.is_some() || path.path.segments.len() > 1)
            {
                let last_segment = path.path.segments.last_mut().expect("last segment");
                last_segment.ident = make_try_fn_ident(&last_segment.ident);
                return Ok(expr);
            }
        }
        Expr::MethodCall(method_call) => {
            method_call.method = make_try_fn_ident(&method_call.method);
            return Ok(expr);
        }
        _ => {}
    }

    Err(syn::Error::new_spanned(
        expr,
        "must be a method call or a qualified function call",
    ))
}
