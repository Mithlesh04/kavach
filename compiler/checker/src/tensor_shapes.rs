// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The shapes `std.tensor`'s own operations give (spec 14.33): what is
//! known while compiling goes in the result's type, and what never fits
//! is an error with the words of the panic it saves
//! (`stdlib/tensor/shapes.kav`, `ops.kav`).

use crate::checker::Checker;
use crate::tensor_types::Size;
use crate::ty::{SizeKind, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;

/// What is known of a tensor's shape: `None` when not even how many
/// dimensions it has.
type Sizes = Option<Vec<Size>>;

/// The reductions, which take a dimension out when given an axis.
const REDUCTIONS: &[&str] = &[
    "sum",
    "prod",
    "min",
    "max",
    "argmin",
    "argmax",
    "mean",
    "var",
    "std",
    "norm",
    "logsumexp",
    "percentile",
];

/// The methods that keep the shape and take an axis.
const ALONG: &[&str] = &["cumsum", "softmax", "log_softmax", "sort", "argsort"];

impl Checker<'_> {
    /// The type `t` of expression `e`, with what is known of the shape
    /// when `e` is one of `std.tensor`'s operations.
    pub(crate) fn tensor_result(&mut self, e: &Expr, t: Ty) -> Ty {
        if self.tensor_def().is_none() {
            return t;
        }
        // `t with { shape: [6] }` has another shape.
        if let ExprKind::With { fields, .. } = &e.kind
            && self.is_tensor(&t)
            && (fields.iter()).any(|(n, _)| matches!(n.name.as_str(), "shape" | ""))
        {
            return self.inf.shallow(&t);
        }
        match self.inf.shallow_keep(&t) {
            // `tensor.zeros` may fail with a `MemoryError`.
            Ty::Result(ok, error) if self.is_plain_tensor(&ok) => {
                let sizes = self.result_sizes(e);
                Ty::Result(Box::new(self.with_sizes(*ok, sizes)), error)
            }
            plain if self.is_plain_tensor(&plain) => {
                let sizes = self.result_sizes(e);
                self.with_sizes(plain, sizes)
            }
            _ => t,
        }
    }

    /// The type of `e`'s value: a `MemoryError` nothing handles is a
    /// panic, so the value is there (spec 5.10).
    fn value_type(&self, e: &Expr) -> Option<Ty> {
        Some(match self.type_at(e.type_span())? {
            Ty::Result(ok, _) => *ok,
            t => t,
        })
    }

    fn is_plain_tensor(&self, t: &Ty) -> bool {
        matches!(self.inf.shallow_keep(t), Ty::Adt(d, _) if Some(d) == self.tensor_def())
    }

    fn result_sizes(&mut self, e: &Expr) -> Sizes {
        match &e.kind {
            ExprKind::Unary(UnaryOp::Neg | UnaryOp::BitNot, x) => self.operand(x),
            ExprKind::Binary(BinaryOp::MatMul, l, r) => {
                let (a, b) = (self.operand(l), self.operand(r));
                self.product(a, b, e.span)
            }
            ExprKind::Binary(op, l, r) => {
                let (a, b) = (self.operand(l), self.operand(r));
                self.broadcast(a, b, op.as_str(), e.span)
            }
            ExprKind::Index { base, index } => self.indexed(base, index),
            ExprKind::Call { callee, args, .. } => {
                // `Tensor<U>(t)` keeps the shape.
                if self.tensor_casts.contains(&(e.span.start, e.span.end)) {
                    return self.operand(&args.first()?.value);
                }
                match &callee.kind {
                    ExprKind::Name(id) => self.made_sizes(id, args, e.span),
                    ExprKind::Field {
                        base,
                        name,
                        optional: false,
                    } => match self.value_type(base) {
                        Some(t) if self.is_tensor(&t) => {
                            let own = self.sizes_of(&t);
                            self.method_sizes(own, &name.name, args, e.span)
                        }
                        _ => self.made_sizes(name, args, e.span),
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The sizes of an operand: a number's are `[]`.
    fn operand(&self, e: &Expr) -> Sizes {
        let t = self.value_type(e)?;
        match self.inf.shallow(&t) {
            Ty::Prim(_) | Ty::Param(_) | Ty::Var(_) => Some(Vec::new()),
            _ => self.sizes_of(&t),
        }
    }

    /// The sizes a shape given as an argument has: a list's written out,
    /// `u.shape` of a tensor `u`, or only how many there are.
    fn shape_given(&self, e: &Expr) -> Sizes {
        match &e.kind {
            ExprKind::List(items) => return Some(items.iter().map(|x| self.size(x)).collect()),
            ExprKind::Field { base, name, .. } if name.name == "shape" => {
                let t = self.value_type(base)?;
                if self.is_tensor(&t) {
                    return self.sizes_of(&t);
                }
            }
            ExprKind::Name(id) => {
                let def = self.res.uses.get(&id.span.start);
                if let Some(n) = def.and_then(|d| self.sizes.lists.get(d)) {
                    return Some(vec![None; *n]);
                }
            }
            _ => {}
        }
        match self.inf.shallow_keep(&self.value_type(e)?) {
            Ty::Sized(_, SizeKind::Len, n) => match self.inf.shallow_keep(&n) {
                Ty::Num(n) => Some(vec![None; usize::try_from(n).ok()?]),
                _ => None,
            },
            _ => None,
        }
    }

    /// A size written as a number, a constant or a number parameter.
    fn size(&self, e: &Expr) -> Size {
        if let Some(n) = self.const_num(e) {
            return (n >= 0).then_some(Ty::Num(n));
        }
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = *self.res.uses.get(&id.span.start)?;
        self.is_num_param(def).then_some(Ty::Param(def))
    }

    /// The sizes a function of `std.tensor` named by `name` makes.
    fn made_sizes(&mut self, name: &Ident, args: &[Arg], span: Span) -> Sizes {
        let def = self.res.def_at(name.span.start)?;
        let at = def.span?;
        if def.kind != DefKind::Fn
            || self.res.modules[self.res.module_at(at.start)].name != "std.tensor"
        {
            return None;
        }
        let made = def.name.clone();
        match made.as_str() {
            "full" | "zeros" | "ones" | "random" | "normal" | "random_int" => {
                self.shape_given(given(args, "shape", 0)?)
            }
            "random_from" | "normal_from" | "from_bytes" | "view_bytes" => {
                self.shape_given(given(args, "shape", 1)?)
            }
            "of" => Some(match &given(args, "items", 0)?.kind {
                ExprKind::List(items) => vec![Some(Ty::Num(items.len() as i64))],
                _ => vec![None],
            }),
            "of_rows" => Some(match &given(args, "rows", 0)?.kind {
                ExprKind::List(rows) if !rows.is_empty() => {
                    let counts: Vec<Option<usize>> = (rows.iter())
                        .map(|r| match &r.kind {
                            ExprKind::List(items) => Some(items.len()),
                            _ => None,
                        })
                        .collect();
                    let cols = counts[0].filter(|_| counts.iter().all(|c| *c == counts[0]));
                    let rows = Some(Ty::Num(rows.len() as i64));
                    vec![rows, cols.map(|c| Ty::Num(c as i64))]
                }
                _ => vec![None, None],
            }),
            "eye" => {
                let n = self.size(given(args, "n", 0)?);
                Some(vec![n.clone(), n])
            }
            "arange" | "linspace" => Some(vec![None]),
            "where" => {
                let mask = self.operand(given(args, "mask", 0)?);
                let a = self.operand(given(args, "a", 1)?);
                let b = self.operand(given(args, "b", 2)?);
                let picked = self.broadcast(a, b, "where", span);
                self.broadcast(mask, picked, "where", span)
            }
            _ => None,
        }
    }

    /// The sizes method `name` of a tensor with sizes `own` gives.
    fn method_sizes(&mut self, own: Sizes, name: &str, args: &[Arg], span: Span) -> Sizes {
        match name {
            "map" | "clamp" | "inv" => own,
            "unique" => Some(vec![None]),
            "solve" => self.operand(given(args, "b", 0)?),
            "matmul" => {
                let other = self.operand(given(args, "other", 0)?);
                self.product(own, other, span)
            }
            "transpose" => {
                let mut own = own?;
                let n = own.len();
                if n < 2 {
                    self.never(span, format!("`transpose` swaps the last two dimensions, and this tensor has {n} (spec 14.33)"));
                    return None;
                }
                own.swap(n - 1, n - 2);
                Some(own)
            }
            "reshape" => {
                let to = self.shape_given(given(args, "shape", 0)?);
                if let (Some(a), Some(b)) = (count(&own), count(&to))
                    && a != b
                {
                    let (from, into) = (own.unwrap_or_default(), to.clone().unwrap_or_default());
                    let (from, into) = (self.shape_shown(&from), self.shape_shown(&into));
                    self.never(span, format!("a tensor of shape {from} holds {a} numbers, and {into} holds {b}: `reshape` keeps how many there are (spec 14.33)"));
                }
                to
            }
            _ if ALONG.contains(&name) => {
                let own = own?;
                if let Some(axis) = given(args, "axis", 0) {
                    self.axis(axis, own.len(), name)?;
                }
                Some(own)
            }
            _ if REDUCTIONS.contains(&name) => {
                let place = if name == "percentile" { 1 } else { 0 };
                let mut own = own?;
                let axis = given(args, "axis", place)?;
                match self.axis(axis, own.len(), name)? {
                    Some(k) => {
                        own.remove(k);
                        Some(own)
                    }
                    None => Some(vec![None; own.len().checked_sub(1)?]),
                }
            }
            _ => None,
        }
    }

    /// The axis `e` says, `Some(None)` when it is known only while
    /// running, and `None` when a tensor of `dims` dimensions has no such
    /// axis, an error here.
    fn axis(&mut self, e: &Expr, dims: usize, what: &str) -> Option<Option<usize>> {
        let Some(k) = self.const_num(e) else {
            return Some(None);
        };
        match usize::try_from(k) {
            Ok(k) if k < dims => Some(Some(k)),
            // A negative axis has its own message (`check_written_axis`).
            Err(_) => None,
            Ok(_) => {
                let has = match dims {
                    0 => "a tensor of 0 dimensions has none".to_string(),
                    1 => "a tensor of 1 dimension has only axis 0".to_string(),
                    n => format!("a tensor of {n} dimensions has axes 0 to {}", n - 1),
                };
                self.never(
                    e.span,
                    format!("`{what}` has no axis {k}: {has} (spec 14.33)"),
                );
                None
            }
        }
    }

    /// `t[0:2, 1]`: each index that is one number takes its dimension out.
    fn indexed(&self, base: &Expr, index: &Expr) -> Sizes {
        let parts = match &index.kind {
            ExprKind::Dims(parts) => parts.as_slice(),
            _ => std::slice::from_ref(index),
        };
        let mut left = Vec::new();
        let own = self.sizes_of(&self.value_type(base)?);
        let mut sizes = own.map(|own| own.into_iter());
        for p in parts {
            let size = match &mut sizes {
                Some(sizes) => Some(sizes.next()?),
                None => None,
            };
            match &p.kind {
                ExprKind::FromEnd(_) => {}
                ExprKind::Part {
                    start: None,
                    end: None,
                    step: None,
                } => left.push(size.flatten()),
                ExprKind::Part { .. } => left.push(None),
                _ => match self.inf.shallow(&self.value_type(p)?) {
                    Ty::Prim(_) => {}
                    Ty::Var(v) if self.inf.kind(v).is_whole() => {}
                    // `t[mask]`: the numbers it picks, in one dimension.
                    t if self.is_tensor(&t) => return Some(vec![None]),
                    _ => return None,
                },
            }
        }
        left.extend(sizes?);
        Some(left)
    }

    /// `a` and `b` brought to one shape (spec 14.33): sizes are matched
    /// from the last one, and a 1 is repeated.
    fn broadcast(&mut self, a: Sizes, b: Sizes, op: &str, span: Span) -> Sizes {
        let (a, b) = (a?, b?);
        let n = a.len().max(b.len());
        let one = || Some(Ty::Num(1));
        let at = |s: &[Size], i: usize| match (i + s.len()).checked_sub(n) {
            Some(k) => s[k].clone(),
            None => one(),
        };
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let (x, y) = (at(&a, i), at(&b, i));
            out.push(match (&x, &y) {
                _ if x == y => x,
                (Some(Ty::Num(1)), _) => y,
                (_, Some(Ty::Num(1))) => x,
                (Some(Ty::Num(p)), Some(Ty::Num(q))) => {
                    let (sa, sb) = (self.shape_shown(&a), self.shape_shown(&b));
                    self.never(span, format!("`{op}` can't broadcast {sa} with {sb}: sizes {p} and {q} don't fit, and neither is 1 (spec 14.33)"));
                    return None;
                }
                // The other is this size or 1, or the operation panics.
                (Some(Ty::Num(_)), _) => x,
                (_, Some(Ty::Num(_))) => y,
                _ => None,
            });
        }
        Some(out)
    }

    /// The sizes of `a @ b`: a 1-D `a` is a row and a 1-D `b` a column,
    /// that dimension taken out of the result.
    fn product(&mut self, a: Sizes, b: Sizes, span: Span) -> Sizes {
        let (a, b) = (a?, b?);
        if a.is_empty() || b.is_empty() {
            let (a, b) = (self.shape_shown(&a), self.shape_shown(&b));
            self.never(
                span,
                format!("`@` needs tensors of 1 dimension or more: {a} and {b} (spec 14.33)"),
            );
            return None;
        }
        let (k, k2) = (&a[a.len() - 1], &b[b.len().saturating_sub(2)]);
        if let (Some(Ty::Num(k)), Some(Ty::Num(k2))) = (k, k2)
            && k != k2
        {
            let which = if b.len() == 1 { "size" } else { "next to last" };
            let (a, b) = (self.shape_shown(&a), self.shape_shown(&b));
            self.never(
                span,
                format!(
                    "`@` needs {a}'s last size ({k}) to match {b}'s {which} ({k2}) (spec 14.33)"
                ),
            );
            return None;
        }
        let batch = |s: &[Size]| s[..s.len().saturating_sub(2)].to_vec();
        let mut out = self.broadcast(Some(batch(&a)), Some(batch(&b)), "@", span)?;
        if a.len() > 1 {
            out.push(a[a.len() - 2].clone());
        }
        if b.len() > 1 {
            out.push(b[b.len() - 1].clone());
        }
        Some(out)
    }

    /// `x += y`, `x @= y`: the result must keep to `x`'s written type
    /// `slot`, which says something of its shape (spec 14.33).
    pub(crate) fn tensor_assigned(&mut self, op: BinaryOp, x: &Expr, y: &Expr, slot: &Ty) {
        if !matches!(self.inf.shallow_keep(slot), Ty::Sized(..)) || !self.is_tensor(slot) {
            return;
        }
        let (a, b) = (self.sizes_of(slot), self.operand(y));
        let span = Span::new(x.span.start as usize, y.span.end as usize);
        let before = self.errors.len();
        let sizes = match op {
            BinaryOp::MatMul => self.product(a, b, span),
            _ => self.broadcast(a, b, op.as_str(), span),
        };
        if self.errors.len() > before {
            return;
        }
        let made = self.with_sizes(slot.clone(), sizes);
        if !self.fits_ty(&made, slot) {
            let (slot, op) = (self.show(slot), op.as_str());
            self.error(span, Code::CanFail, format!("`{op}=` may give another shape than `{slot}` has: write `x = try {slot}(x {op} y)`, or leave the shape out of the variable's type (spec 14.33)"));
        }
    }

    /// `t.shape = …` where `t`'s type says something of its shape: it
    /// would no longer be true (spec 14.33).
    pub(crate) fn check_shape_kept(&mut self, target: &Expr) {
        let mut at = target;
        loop {
            at = match &at.kind {
                ExprKind::Index { base, .. } | ExprKind::TupleField { base, .. } => base,
                ExprKind::Field { base, name, .. } => {
                    if name.name == "shape"
                        && let Some(t) = self.value_type(base)
                        && matches!(self.inf.shallow_keep(&t), Ty::Sized(..))
                        && self.is_tensor(&t)
                    {
                        let shown = self.show(&t);
                        self.error(target.span, Code::CannotChange, format!("a `{shown}` keeps its shape: use `t.reshape(…)`, which gives another tensor (spec 14.33)"));
                        return;
                    }
                    base
                }
                _ => return,
            };
        }
    }

    /// An operation that would panic each time it runs (spec 7.7).
    fn never(&mut self, span: Span, message: String) {
        self.error(span, Code::AlwaysFails, message);
    }
}

/// The argument named `name`, or else the one at place `at`.
fn given<'e>(args: &'e [Arg], name: &str, at: usize) -> Option<&'e Expr> {
    (args.iter())
        .find(|a| a.name.as_ref().is_some_and(|n| n.name == name))
        .or_else(|| args.get(at).filter(|a| a.name.is_none()))
        .map(|a| &a.value)
}

/// How many numbers a tensor of these sizes holds, when each is known.
fn count(sizes: &Sizes) -> Option<i64> {
    let sizes = sizes.as_ref()?;
    sizes.iter().try_fold(1i64, |n, s| match s {
        Some(Ty::Num(k)) => n.checked_mul(*k),
        _ => None,
    })
}
