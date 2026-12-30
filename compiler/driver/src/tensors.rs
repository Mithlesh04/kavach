// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the checker found of `std.tensor`'s own rules becomes plain
//! code (spec 14.33, `compiler/checker/src/std_tensor.rs`):
//! `Tensor<U>(t)` is `t.converted<U>()`, and a number `x` given where a
//! tensor is asked for is `Tensor(shape: [], items: [x])`. `Tensor<T,
//! dims: 2>(t)` is `t.with_dims(2, "T")`, and `Tensor<T, shape: [2,
//! 3]>(t)` is `t.with_shape([2, 3], "T")`. The nodes made
//! here get their types too; each has a span no other node has: the
//! number's own, the other way round, or one past it.

use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::*;
use kavach_checker::{Checked, Prim, SizeKind, TensorFit, Ty};
use kavach_resolver::{DefId, Resolution};
use std::collections::HashMap;

struct Calls<'c> {
    checked: &'c Checked,
    tensor: Option<DefId>,
    made: HashMap<(u32, u32), Ty>,
    uses: Vec<(u32, DefId)>,
}

fn key(span: Span) -> (u32, u32) {
    (span.start, span.end)
}

fn named(name: &str, value: Expr) -> Arg {
    let at = value.span.start as usize;
    Arg {
        name: Some(Ident {
            name: name.to_string(),
            span: Span::new(at, at),
        }),
        value,
    }
}

impl Calls<'_> {
    /// `Tensor(shape: [], items: [x])`, for the number `x`.
    fn wrapped(&mut self, x: Expr, ty: Ty) -> Expr {
        let (s, e) = (x.span.start as usize, x.span.end as usize);
        let item = match &ty {
            Ty::Adt(_, args) => args.first().cloned().unwrap_or(Ty::Error),
            _ => Ty::Error,
        };
        let (shape_at, items_at, call) =
            (Span::new(e + 1, s), Span::new(e + 2, s), Span::new(e, s));
        self.made
            .insert(key(shape_at), Ty::List(Box::new(Ty::Prim(Prim::Int))));
        self.made.insert(key(items_at), Ty::List(Box::new(item)));
        self.made.insert(key(call), ty);
        if let Some(def) = self.tensor {
            self.uses.push((e as u32, def));
        }
        let list = |items: Vec<Expr>, span: Span| Expr {
            kind: ExprKind::List(items),
            span,
        };
        let callee = Expr {
            kind: ExprKind::Name(Ident {
                name: "Tensor".to_string(),
                span: Span::new(e, e),
            }),
            span: Span::new(e, e),
        };
        let args = vec![
            named("shape", list(Vec::new(), shape_at)),
            named("items", list(vec![x], items_at)),
        ];
        Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                generics: Vec::new(),
                args,
            },
            span: call,
        }
    }

    /// `Tensor<T, dims: 2>(t)` as a call of the tensor's own method. The
    /// numbers keep the spans they have in the type.
    fn fitted(&mut self, e: &mut Expr, fit: &TensorFit) {
        let ExprKind::Call { generics, args, .. } = &mut e.kind else {
            return;
        };
        let written = std::mem::take(generics)
            .into_iter()
            .find_map(|g| match g.kind {
                TypeKind::Num { value, .. } => Some(*value),
                _ => None,
            });
        let (Some(arg), Some(mut sizes)) = (args.pop(), written) else {
            return;
        };
        let int = Ty::Prim(Prim::Int);
        let mut settle = |x: &mut Expr, t: &Ty| {
            // A number parameter stays its name.
            if let Ty::Num(n) = t {
                x.kind = ExprKind::Int(u64::try_from(*n).unwrap_or_default());
            }
            self.made.insert(key(x.span), int.clone());
        };
        match (&mut sizes.kind, &fit.sizes) {
            (ExprKind::List(xs), Ty::Tuple(ts)) => {
                xs.iter_mut().zip(ts).for_each(|(x, t)| settle(x, t));
                self.made
                    .insert(key(sizes.span), Ty::List(Box::new(int.clone())));
            }
            _ => settle(&mut sizes, &fit.sizes),
        }
        let text_at = Span::new(sizes.span.end as usize, sizes.span.start as usize);
        self.made.insert(key(text_at), Ty::Prim(Prim::String));
        let item = Expr {
            kind: ExprKind::Str(vec![StrPart::Text(fit.item.clone())]),
            span: text_at,
        };
        let name = match fit.kind {
            SizeKind::Shape => "with_shape",
            _ => "with_dims",
        };
        e.kind = method(arg.value, name, e.span, Vec::new(), vec![sizes, item]);
    }
}

/// `base.name<generics>(args)`.
fn method(
    base: Expr,
    name: &str,
    span: Span,
    generics: Vec<TypeExpr>,
    args: Vec<Expr>,
) -> ExprKind {
    let at = base.span.end as usize;
    let callee = Expr {
        kind: ExprKind::Field {
            base: Box::new(base),
            name: Ident {
                name: name.to_string(),
                span: Span::new(at, at),
            },
            optional: false,
        },
        span,
    };
    ExprKind::Call {
        callee: Box::new(callee),
        generics,
        args: (args.into_iter())
            .map(|value| Arg { name: None, value })
            .collect(),
    }
}

impl VisitMut for Calls<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        if let Some(ty) = self.checked.as_tensors.get(&key(e.span)) {
            let x = std::mem::replace(
                e,
                Expr {
                    kind: ExprKind::None,
                    span: e.span,
                },
            );
            *e = self.wrapped(x, ty.clone());
            return;
        }
        if let Some(fit) = self.checked.numbers.fits.get(&key(e.span)) {
            self.fitted(e, fit);
            return;
        }
        if !self.checked.tensor_casts.contains(&key(e.span)) {
            return;
        }
        // `Tensor<U>(t)` is `t.converted<U>()`.
        let ExprKind::Call { generics, args, .. } = &mut e.kind else {
            return;
        };
        let (Some(arg), generics) = (args.pop(), std::mem::take(generics)) else {
            return;
        };
        e.kind = method(arg.value, "converted", e.span, generics, Vec::new());
    }
}

/// Turns tensor conversions and numbers given as tensors into the calls
/// they stand for.
pub(crate) fn to_calls(file: &mut File, checked: &mut Checked, resolution: &mut Resolution) {
    let fits = &checked.numbers.fits;
    if checked.tensor_casts.is_empty() && checked.as_tensors.is_empty() && fits.is_empty() {
        return;
    }
    let mut calls = Calls {
        checked,
        tensor: resolution.std_type("Tensor"),
        made: HashMap::new(),
        uses: Vec::new(),
    };
    kavach_ast::visit::walk_file(&mut calls, file);
    let (made, uses) = (calls.made, calls.uses);
    checked.expr_types.extend(made);
    resolution.uses.extend(uses);
}
