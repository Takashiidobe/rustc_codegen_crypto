use rustc_attr_ir::{AttrArgs, Attribute};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol};

use crate::error::{CodegenError, Result};

#[derive(Clone, Debug, Default)]
pub struct FnCryptoAttrs {
    pub constant_time: Option<Span>,
    pub public: Option<Span>,
    pub no_branches: bool,
    pub unroll: bool,
    pub public_params: Vec<bool>,
}

fn match_crypto_tool_attr(attr: &Attribute) -> Option<(&str, &AttrArgs, Span)> {
    let Attribute::Tool { item, .. } = attr else {
        return None;
    };
    let [ns, name] = item.path.segments.as_ref() else {
        return None;
    };
    if ns.as_str() != "crypto" {
        return None;
    }
    Some((name.as_str(), &item.args, item.span))
}

pub fn parse_fn_attrs(tcx: TyCtxt<'_>, def_id: DefId) -> Result<FnCryptoAttrs> {
    let mut out = FnCryptoAttrs::default();
    let crypto = Symbol::intern("crypto");
    let constant_time = Symbol::intern("constant_time");
    let public = Symbol::intern("public");

    for item in tcx.tool_attrs(def_id, &[crypto, constant_time]) {
        out.constant_time = Some(item.span);
        match &item.args {
            AttrArgs::Empty => {}
            AttrArgs::Delimited(delim) => {
                let mut found_any = false;
                for tree in delim.tokens.iter() {
                    match tree {
                        rustc_ast::tokenstream::TokenTree::Token(tok, _) => {
                            if let Some((sym, _)) = tok.ident() {
                                match sym.as_str() {
                                    "no_branches" => {
                                        out.no_branches = true;
                                        found_any = true;
                                    }
                                    "unroll" => {
                                        out.unroll = true;
                                        found_any = true;
                                    }
                                    _ => {
                                        return Err(CodegenError::InvalidCryptoAttr {
                                            span: item.span,
                                            detail: "expected `no_branches` or `unroll` inside `#[crypto::constant_time(...)]`".to_string(),
                                        });
                                    }
                                }
                            } else if matches!(tok.kind, rustc_ast::token::TokenKind::Comma) {
                                continue;
                            } else {
                                return Err(CodegenError::InvalidCryptoAttr {
                                    span: item.span,
                                    detail: "expected `no_branches` or `unroll` inside `#[crypto::constant_time(...)]`".to_string(),
                                });
                            }
                        }
                        _ => {
                            return Err(CodegenError::InvalidCryptoAttr {
                                span: item.span,
                                detail: "expected `no_branches` or `unroll` inside `#[crypto::constant_time(...)]`".to_string(),
                            });
                        }
                    }
                }
                if !found_any {
                    return Err(CodegenError::InvalidCryptoAttr {
                        span: item.span,
                        detail: "expected `no_branches` or `unroll` inside `#[crypto::constant_time(...)]`".to_string(),
                    });
                }
            }
            AttrArgs::Eq { .. } => {
                return Err(CodegenError::InvalidCryptoAttr {
                    span: item.span,
                    detail: "`#[crypto::constant_time]` does not take a `=` value".to_string(),
                });
            }
        }
    }

    for item in tcx.tool_attrs(def_id, &[crypto, public]) {
        if !matches!(item.args, AttrArgs::Empty) {
            return Err(CodegenError::InvalidCryptoAttr {
                span: item.span,
                detail: "`#[crypto::public]` does not take arguments".to_string(),
            });
        }
        out.public = Some(item.span);
    }

    if let (Some(ct_span), Some(_)) = (out.constant_time, out.public) {
        return Err(CodegenError::InvalidCryptoAttr {
            span: ct_span,
            detail: "function cannot be both `#[crypto::constant_time]` and `#[crypto::public]`"
                .to_string(),
        });
    }

    if let Some(local_def_id) = def_id.as_local()
        && let Some(body) = tcx.hir_maybe_body_owned_by(local_def_id)
    {
        out.public_params = Vec::with_capacity(body.params.len());
        for param in body.params {
            let mut is_public = out.public.is_some();
            for attr in tcx.hir_attrs(param.hir_id) {
                let Some((name, args, span)) = match_crypto_tool_attr(attr) else {
                    continue;
                };
                match name {
                    "public" => {
                        if !matches!(args, AttrArgs::Empty) {
                            return Err(CodegenError::InvalidCryptoAttr {
                                span,
                                detail: "`#[crypto::public]` on a parameter does not take arguments"
                                    .to_string(),
                            });
                        }
                        is_public = true;
                    }
                    other => {
                        return Err(CodegenError::InvalidCryptoAttr {
                            span,
                            detail: format!("unsupported `crypto::{other}` attribute on parameter"),
                        });
                    }
                }
            }
            out.public_params.push(is_public);
        }
    }

    Ok(out)
}
