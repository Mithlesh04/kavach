// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Tensor<Float, dims: 2>` and `Tensor<Float, shape: [3, 4]>` (spec
//! 14.33, 2.9): the types as they are written and shown, where one fits
//! another, and `try Tensor<T, dims: 2>(t)`. The shapes operations give
//! are in `tensor_shapes.rs`.

use crate::checker::Checker;
use crate::ty::{SizeKind, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

/// The most dimensions `dims` may say (spec 14.33), as NumPy's most.
const MOST_DIMS: i64 = 64;

/// One size of a shape: a `Num`, a number parameter's `Param`, or `None`
/// when it is known only while running.
pub(crate) type Size = Option<Ty>;

/// `try Tensor<Float, dims: 2>(t)`: what the driver writes the call with.
#[derive(Clone, Debug)]
pub struct TensorFit {
    /// The item type as it is shown, for the `SizeError`.
    pub item: String,
    pub kind: SizeKind,
    /// The number of dimensions, or the tuple of the sizes: each a `Num`
    /// or a number parameter's `Param`.
    pub sizes: Ty,
}

impl Checker<'_> {
    /// Whether `t` is a tensor, whatever its type says of its shape.
    pub(crate) fn is_tensor(&self, t: &Ty) -> bool {
        matches!(self.inf.shallow(t), Ty::Adt(d, _) if Some(d) == self.tensor_def())
    }

    /// `Tensor<T>`, `Tensor<T, dims: 2>` or `Tensor<T, shape: [3, 4]>`,
    /// written in the program.
    pub(crate) fn written_tensor(
        &mut self,
        def: DefId,
        written: &[TypeExpr],
        self_ty: Option<&Ty>,
        span: Span,
    ) -> Ty {
        let is_num = |g: &&TypeExpr| matches!(g.kind, TypeKind::Num { .. });
        let nums: Vec<&TypeExpr> = written.iter().filter(is_num).collect();
        let types: Vec<TypeExpr> = written.iter().filter(|g| !is_num(g)).cloned().collect();
        let mut args = self.adt_args(def, &types, self_ty, span, false);
        // `const t: Tensor<dims: 2> = …`: the item type is inferred.
        if args.is_empty() && !nums.is_empty() {
            args = vec![self.fresh()];
        }
        self.written_bounds.push((def, args.clone(), span, None));
        let base = Ty::Adt(def, args);
        self.written_tensors.push((span, base.clone()));
        self.tensor_sized(base, &nums)
    }

    /// `base`, a tensor's type, with what `nums` say of its shape.
    pub(crate) fn tensor_sized(&mut self, base: Ty, nums: &[&TypeExpr]) -> Ty {
        let mut found: Option<(SizeKind, Ty)> = None;
        for n in nums {
            let TypeKind::Num { name, value } = &n.kind else {
                continue;
            };
            let kind = match name.as_ref().map(|n| n.name.as_str()) {
                Some("dims") => SizeKind::Dims,
                Some("shape") => SizeKind::Shape,
                Some(other) => {
                    self.error(n.span, Code::Arguments, format!("`Tensor` has no number `{other}`: it takes `dims`, how many dimensions it has, or `shape`, its sizes (spec 14.33)"));
                    continue;
                }
                None => {
                    let help = match self.const_num(value) {
                        Some(v) => format!("`dims: {v}`"),
                        None => "`dims: 2`, or `shape: [3, 4]`".to_string(),
                    };
                    self.error(
                        n.span,
                        Code::Arguments,
                        format!("a number in a type has a name: write {help} (spec 2.9)"),
                    );
                    continue;
                }
            };
            if found.is_some() {
                self.error(n.span, Code::Arguments, "a tensor's type has `dims` or `shape`, not both: a shape says how many dimensions there are (spec 14.33)");
                continue;
            }
            let sizes = match kind {
                SizeKind::Shape => self.written_shape(value),
                _ => self.written_dims(value),
            };
            found = Some((kind, sizes));
        }
        match found {
            Some((_, Ty::Error)) | None => base,
            Some((kind, sizes)) => Ty::Sized(Box::new(base), kind, Box::new(sizes)),
        }
    }

    fn written_dims(&mut self, value: &Expr) -> Ty {
        match self.num_arg(value, "Tensor", "dims") {
            Ty::Num(n) if !(0..=MOST_DIMS).contains(&n) => {
                self.error(
                    value.span,
                    Code::Literal,
                    format!("`dims` is from 0 to {MOST_DIMS}, not {n} (spec 14.33)"),
                );
                Ty::Error
            }
            n => n,
        }
    }

    fn written_shape(&mut self, value: &Expr) -> Ty {
        let ExprKind::List(items) = &value.kind else {
            self.error(
                value.span,
                Code::Literal,
                "a shape is a list of sizes, written out: `shape: [3, 4]` (spec 14.33)",
            );
            return Ty::Error;
        };
        let sizes: Vec<Ty> = (items.iter())
            .map(|x| match self.num_arg(x, "Tensor", "dims") {
                Ty::Num(n) if n < 0 => {
                    self.error(
                        x.span,
                        Code::Literal,
                        format!("a size is 0 or more, not {n} (spec 14.33)"),
                    );
                    Ty::Error
                }
                n => n,
            })
            .collect();
        match sizes.contains(&Ty::Error) {
            true => Ty::Error,
            false => Ty::Tuple(sizes),
        }
    }

    /// What tensor type `t` says of its shape: a size for each dimension,
    /// or `None` when it doesn't say how many there are.
    pub(crate) fn sizes_of(&self, t: &Ty) -> Option<Vec<Size>> {
        let Ty::Sized(_, kind, sizes) = self.inf.shallow_keep(t) else {
            return None;
        };
        match (kind, self.inf.shallow_keep(&sizes)) {
            (SizeKind::Dims, Ty::Num(n)) => Some(vec![None; usize::try_from(n).ok()?]),
            (SizeKind::Shape, Ty::Tuple(sizes)) => Some(
                (sizes.iter())
                    .map(|s| match self.inf.shallow_keep(s) {
                        s @ (Ty::Num(_) | Ty::Param(_)) => Some(s),
                        _ => None,
                    })
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Tensor type `base` saying `sizes`: its shape when each is known,
    /// else how many dimensions it has.
    pub(crate) fn with_sizes(&self, base: Ty, sizes: Option<Vec<Size>>) -> Ty {
        let base = self.inf.shallow(&base);
        let Some(sizes) = sizes.filter(|s| s.len() as i64 <= MOST_DIMS) else {
            return base;
        };
        let dims = Ty::Num(sizes.len() as i64);
        let (kind, sizes) = match sizes.into_iter().collect::<Option<Vec<Ty>>>() {
            Some(sizes) => (SizeKind::Shape, Ty::Tuple(sizes)),
            None => (SizeKind::Dims, dims),
        };
        Ty::Sized(Box::new(base), kind, Box::new(sizes))
    }

    /// Whether what a type says of a tensor's shape, `given`, fits what
    /// another asks, `wanted`: a shape says its dims too.
    pub(crate) fn sizes_fit(&mut self, given: (SizeKind, &Ty), wanted: (SizeKind, &Ty)) -> bool {
        match (given, wanted) {
            ((SizeKind::Shape, sizes), (SizeKind::Dims, dims)) => {
                match self.inf.shallow_keep(sizes) {
                    Ty::Tuple(xs) => self.inf.unify(dims, &Ty::Num(xs.len() as i64)),
                    _ => false,
                }
            }
            ((g, a), (w, b)) => g == w && self.inf.unify(a, b),
        }
    }

    /// The dimensions two tensors of types `a` and `b` have in common,
    /// where they meet in one place (spec 2.9): `dims` when both have as
    /// many, whatever their sizes.
    pub(crate) fn common_dims(&self, a: &Ty, b: &Ty) -> Option<Ty> {
        let (x, y) = (self.sizes_of(a)?, self.sizes_of(b)?);
        (x.len() == y.len()).then_some(Ty::Num(x.len() as i64))
    }

    /// `dims: 2` or `shape: [3, 4]`, as a type is written.
    pub(crate) fn size_shown(&self, kind: SizeKind, sizes: &Ty) -> String {
        let shown = match (kind, self.inf.resolve_keep(sizes)) {
            (SizeKind::Shape, Ty::Tuple(xs)) => {
                let xs: Vec<String> = xs.iter().map(|x| self.show(x)).collect();
                format!("[{}]", xs.join(", "))
            }
            (_, n) => self.show(&n),
        };
        format!("{}: {shown}", kind.name())
    }

    /// The message for a tensor given where one of another shape is
    /// asked for, and its kind: one that never fits, or one whose type
    /// doesn't say.
    pub(crate) fn tensor_mismatch(&self, expected: &Ty, actual: &Ty) -> Option<(Code, String)> {
        let Ty::Sized(base, kind, _) = self.inf.shallow_keep(expected) else {
            return None;
        };
        // `tensor.of([1.0])`'s item type isn't settled yet.
        let same = self.inf.clone().unify(&base, &self.inf.shallow(actual));
        if !same || !matches!(kind, SizeKind::Dims | SizeKind::Shape) || !self.is_tensor(actual) {
            return None;
        }
        let (want, got) = (self.sizes_of(expected), self.sizes_of(actual));
        if let (Some(w), Some(g)) = (&want, &got) {
            let s = if g.len() == 1 { "" } else { "s" };
            let are = if w.len() == 1 { "is" } else { "are" };
            if w.len() != g.len() {
                let message = format!(
                    "a tensor of {} dimension{s} where {} {are} needed (spec 14.33)",
                    g.len(),
                    w.len()
                );
                return Some((Code::TypeMismatch, message));
            }
            let apart = |(a, b): (&Size, &Size)| matches!((a, b), (Some(Ty::Num(a)), Some(Ty::Num(b))) if a != b);
            if w.iter().zip(g).any(apart) {
                let message = format!(
                    "a tensor of shape {} where {} is needed (spec 14.33)",
                    self.shape_shown(g),
                    self.shape_shown(w)
                );
                return Some((Code::TypeMismatch, message));
            }
        }
        let (want, got) = (self.show(expected), self.show(actual));
        Some((
            Code::CanFail,
            format!(
                "a `{got}` may not fit `{want}`, so it becomes one only through `try {want}(…)`, which fails with a `SizeError` when it doesn't fit (spec 2.9)"
            ),
        ))
    }

    /// `[2, 3]`, with `_` for a size not known while compiling.
    pub(crate) fn shape_shown(&self, sizes: &[Size]) -> String {
        let shown: Vec<String> = (sizes.iter())
            .map(|s| s.as_ref().map_or("_".to_string(), |s| self.show(s)))
            .collect();
        format!("[{}]", shown.join(", "))
    }

    /// `Tensor<Float, dims: 2>(t)`, which fails with a `SizeError` when
    /// `t` doesn't fit. It converts no numbers.
    pub(crate) fn tensor_fit(&mut self, generics: &[TypeExpr], arg: &Expr, span: Span) -> Ty {
        let is_num = |g: &&TypeExpr| matches!(g.kind, TypeKind::Num { .. });
        let nums: Vec<&TypeExpr> = generics.iter().filter(is_num).collect();
        let item = generics.iter().find(|g| !is_num(g));
        let got = self.value(arg, None);
        if matches!(self.inf.shallow(&got), Ty::Error) {
            return Ty::Error;
        }
        if !self.is_tensor(&got) {
            let shown = self.show(&got);
            self.error(arg.span, Code::TypeMismatch, format!("this checks a tensor's shape, and this is {}: make a tensor of it first, with `tensor.of` (spec 14.33)", crate::op_impls::a_shown(&shown)));
            return Ty::Error;
        }
        let base = self.inf.shallow(&got);
        if let (Some(g), Ty::Adt(_, args)) = (item, &base) {
            let want = self.lower(g, None);
            if !self.inf.unify(&want, &args[0]) {
                let (want, got) = (self.show(&want), self.show(&args[0]));
                self.error(g.span, Code::TypeMismatch, format!("this checks a shape and converts no numbers, and the tensor holds `{got}`s: convert it first, with `Tensor<{want}>(t)` (spec 14.33)"));
                return Ty::Error;
            }
        }
        let target = self.tensor_sized(base.clone(), &nums);
        let Ty::Sized(_, kind, sizes) = &target else {
            return Ty::Error;
        };
        if let Some((Code::TypeMismatch, message)) = self.tensor_mismatch(&target, &got) {
            self.error(arg.span, Code::AlwaysFails, message);
        }
        let item = match &base {
            Ty::Adt(_, args) => self.show(&args[0]),
            _ => String::new(),
        };
        let fit = TensorFit {
            item,
            kind: *kind,
            sizes: (**sizes).clone(),
        };
        self.sizes.fits.insert((span.start, span.end), fit);
        let error = Ty::Builtin("SizeError", Vec::new());
        Ty::Result(Box::new(target), Box::new(error))
    }
}
