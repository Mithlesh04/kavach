// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu fn` (spec 15): the rules that make one safe to run on the GPU,
//! and the `map` calls that may run there.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

pub(crate) use crate::gpu_walk::Walk;

/// What a `gpu fn` takes and gives, and the only types inside one.
pub(crate) fn gpu_type(t: &Ty) -> bool {
    matches!(
        t,
        Ty::Prim(Prim::Float32 | Prim::Int32 | Prim::UInt32 | Prim::Bool)
    )
}

/// A call that may run on the GPU: its span, the list's item type, the
/// locals its lambda captures, the spans of the captured records' fields
/// it reads, and which method it is.
pub(crate) type GpuCandidate = ((u32, u32), Ty, Vec<DefId>, Vec<(u32, u32)>, GpuCall);

/// A list method that may run on the GPU (spec 15.2).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum GpuCall {
    Map,
    /// `sum(f)` of whole numbers, which the GPU adds exactly.
    Sum((u32, u32)),
    /// `min()` or `max()` of whole numbers.
    MinMax,
    /// `filter(f)` of a list of one of the four types, or of records and
    /// tuples of them (spec 15.5).
    Filter,
    /// `items.group_by(key).map_values(g => g.sum(f))`, `g.len()` or
    /// `g.count(test)` (spec 15.5): the types are checked when lowered.
    GroupSum,
    /// `count_by(key)`, `unique()` or `unique_by(key)` (spec 15.5): the
    /// key's type is checked when the kernel is written.
    Keyed,
}

/// Whether `t` is `Int32` or `UInt32`: a GPU `sum`, `min` or `max` gives
/// exactly what the CPU does in any order (decision 0055).
pub(crate) fn whole32(t: &Ty) -> bool {
    matches!(t, Ty::Prim(Prim::Int32 | Prim::UInt32))
}

/// The list methods that may run on the GPU (spec 15.2), by span: those
/// whose items, captures and fields all fit a `gpu fn`.
pub(crate) fn chosen_maps(
    c: &Checker<'_>,
    expr_types: &HashMap<(u32, u32), Ty>,
) -> HashSet<(u32, u32)> {
    c.gpu_candidates
        .iter()
        .filter(|(_, item, captures, fields, kind)| {
            let item = c.defaulted(item);
            let fits = match kind {
                GpuCall::Map => gpu_item(c, &item),
                // What is added: the total is an `Int` (spec 14.2).
                GpuCall::Sum(f) => {
                    let gives = match expr_types.get(f) {
                        Some(Ty::Fn(_, gives, _)) => whole32(gives),
                        _ => false,
                    };
                    gpu_item(c, &item) && gives
                }
                GpuCall::MinMax => whole32(&item),
                GpuCall::Filter | GpuCall::GroupSum | GpuCall::Keyed => gpu_item(c, &item),
            };
            fits && captures.iter().all(|d| {
                let t = c.locals.get(d).map(|t| c.defaulted(t));
                t.is_some_and(|t| gpu_type(&t))
            }) && fields
                .iter()
                .all(|f| expr_types.get(f).is_some_and(gpu_type))
        })
        .map(|(span, ..)| *span)
        .collect()
}

/// Whether a `map` on the GPU can take items of type `t` (spec 15.2): one
/// of the four types, or a tuple or record of at most 16 of them, as a
/// draw's vertex (spec 15.1).
pub(crate) fn gpu_item(c: &Checker<'_>, t: &Ty) -> bool {
    if gpu_vec(c, t) {
        return true;
    }
    let fields: Vec<Ty> = match t {
        Ty::Tuple(ts) => ts.clone(),
        Ty::Anon(fs, _) => fs.iter().map(|(_, t)| t.clone()).collect(),
        Ty::Adt(def, args) if args.is_empty() => match c.types.get(def).map(|i| &i.shape) {
            Some(crate::checker::Shape::Record(fs)) => {
                fs.iter().map(|f| c.defaulted(&f.ty)).collect()
            }
            _ => return false,
        },
        t => return gpu_type(t),
    };
    (1..=16).contains(&fields.len())
        && fields
            .iter()
            .all(|f| gpu_type(f) || vector(f) || gpu_vec(c, f))
}

/// A vector, matrix or quaternion of `std.vec` of `Float32`s, which the
/// GPU holds as its own types (spec 14.28).
pub(crate) fn gpu_vec(c: &Checker<'_>, t: &Ty) -> bool {
    matches!(t, Ty::Adt(def, args) if c.std_vec_def(*def) && matches!(args[..], [Ty::Prim(Prim::Float32)]))
}

/// A tuple of 2 to 4 `Float32`s: a field a GPU holds as one vector, as a
/// vertex's `position` (spec 15.3).
pub(crate) fn vector(t: &Ty) -> bool {
    matches!(t, Ty::Tuple(ts) if (2..=4).contains(&ts.len()) && ts.iter().all(|t| matches!(t, Ty::Prim(Prim::Float32))))
}

pub(crate) const WHY: &str = "a `gpu fn` works with `Float32`, `Int32`, `UInt32` and `Bool`, and records and tuples of 1 to 16 of them (spec 15.1)";

impl Checker<'_> {
    /// Notes the `gpu fn`s, before bodies are checked, so `map` calls
    /// know them.
    pub(crate) fn collect_gpu_fns(&mut self, file: &File) {
        for item in &file.items {
            if let ItemKind::Fn(f) = &item.kind
                && let (true, Some(&def)) = (f.is_gpu, self.decl.get(&f.name.span.start))
            {
                self.gpu_fns.insert(def);
                self.gpu_stages.insert(def, f.gpu_stage);
                if let Some(n) = f.gpu_device {
                    self.gpu_devices.insert(def, n);
                }
            }
        }
    }

    /// After inference: each `gpu fn`'s signature, body and calls.
    pub(crate) fn check_gpu_fns(&mut self, file: &File) {
        let types: HashMap<(u32, u32), Ty> = self
            .expr_types
            .iter()
            .map(|(s, t)| ((s.start, s.end), self.defaulted(t)))
            .collect();
        let mut fits = self.gpu_fits(file, &types);
        self.gpu_index_fits(file, &types, &mut fits);
        let mut calls: HashMap<DefId, Vec<DefId>> = HashMap::new();
        for item in &file.items {
            let ItemKind::Fn(f) = &item.kind else {
                continue;
            };
            let Some(&def) = self.decl.get(&f.name.span.start).filter(|_| f.is_gpu) else {
                continue;
            };
            self.gpu_signature(f, def);
            self.group_signature(f, def);
            let mut walk = Walk::new(&types, &fits);
            (walk.lists, walk.textures) = self.kernel_signature(f, def);
            walk.lists.extend(self.group_lists(f));
            walk.fields = self.draw_lists(f, def);
            walk.told = self.gpu_signature_types(def);
            walk.fragment = f.gpu_stage == GpuStage::Fragment;
            walk.texture_list = self.texture_list(f, def);
            // `std.random`'s `gpu fn`s run Kavach on the CPU and the code
            // the compiler writes for them on the GPU (decision 0181).
            let own = self.res.modules[self.res.module_at(f.name.span.start)]
                .name
                .starts_with("std.random");
            if let Some(body) = f.body.as_ref().filter(|_| !own) {
                walk.block(self, body);
            }
            for (span, message) in walk.errors {
                self.error(span, Code::Gpu, message);
            }
            calls.insert(def, walk.calls);
        }
        self.gpu_recursion(file, &calls);
    }

    /// A fragment fn's list of textures, which it picks from (spec 15.3).
    fn texture_list(&self, f: &FnDecl, def: DefId) -> Option<DefId> {
        let sig = self
            .fns
            .get(&def)
            .filter(|_| f.gpu_stage == GpuStage::Fragment)?;
        let list = Ty::List(Box::new(self.builtin_ty("Texture")));
        let params = f.params.iter().filter(|p| p.name.name != "self");
        let (p, _) = params
            .zip(&sig.params)
            .find(|(_, info)| self.inf.resolve(&info.ty) == list)?;
        self.decl.get(&p.name.span.start).copied()
    }

    /// Inside a `gpu fn`, a number with no other type is an `Int32` or a
    /// `Float32`, not an `Int` or a `Float` (spec 15.1).
    pub(crate) fn gpu_literal_defaults(&mut self, file: &File) {
        let bodies: Vec<Span> = file
            .items
            .iter()
            .filter_map(|item| match &item.kind {
                ItemKind::Fn(f) if f.is_gpu => f.body.as_ref().map(|b| b.span),
                _ => None,
            })
            .collect();
        let inside = |s: &Span| bodies.iter().any(|b| b.start <= s.start && s.end <= b.end);
        let open: Vec<Ty> = self
            .expr_types
            .iter()
            .filter(|(s, _)| inside(s))
            .map(|(_, t)| t.clone())
            .collect();
        for t in open {
            let t = match self.inf.resolve(&t) {
                Ty::Range(item) => *item,
                t => t,
            };
            if let Ty::Var(v) = self.inf.shallow(&t) {
                let prim = match self.inf.kind(v) {
                    crate::infer::VarKind::IntLiteral => Prim::Int32,
                    crate::infer::VarKind::FloatLiteral => Prim::Float32,
                    crate::infer::VarKind::WideLiteral => Prim::BigInt,
                    crate::infer::VarKind::Any => continue,
                };
                self.inf.unify(&t, &Ty::Prim(prim));
            }
        }
    }

    fn gpu_signature(&mut self, f: &FnDecl, def: DefId) {
        if !f.generics.is_empty() || f.errors.is_some() || !f.uses.is_empty() {
            self.error(
                f.name.span,
                Code::Gpu, "a `gpu fn` can't be generic, fail (`!`) or use capabilities: on the GPU it runs alone, item by item (spec 15.1)",
            );
        }
        // A draw's corners and pixels (spec 15.3); a kernel's lists (15.7).
        if f.gpu_stage == GpuStage::Kernel {
            return;
        }
        if f.gpu_stage != GpuStage::Compute {
            return self.stage_signature(f, def);
        }
        let Some(sig) = self.fns.get(&def).cloned() else {
            return;
        };
        let typed = f.params.iter().filter(|p| p.name.name != "self");
        for (p, info) in typed.zip(&sig.params) {
            let t = self.inf.resolve(&info.ty);
            if !gpu_item(self, &t) {
                let shown = self.show(&t);
                self.error(
                    p.name.span,
                    Code::Gpu,
                    format!(
                        "`{}` is {}, and {WHY}",
                        p.name.name,
                        crate::op_impls::a_shown(&shown)
                    ),
                );
            }
        }
        // A `gpu fn` gives its result back, called from `map` or from
        // another `gpu fn` alike (spec 15.1).
        let inout = f.params.iter().find(|p| p.is_inout);
        if let Some(p) = inout {
            self.error(
                p.name.span,
                Code::Gpu, format!(
                    "a `gpu fn` can't take `inout` parameters: give the new value back instead, as `gpu fn {}({}: Float32) -> Float32` (spec 15.1)",
                    f.name.name, p.name.name
                ),
            );
        }
        let ret = self.inf.resolve(&sig.ret);
        if !gpu_item(self, &ret) && inout.is_none() {
            let shown = self.show(&ret);
            self.error(
                f.name.span,
                Code::Gpu,
                format!(
                    "`{}` gives {}, and {WHY}",
                    f.name.name,
                    crate::op_impls::a_shown(&shown)
                ),
            );
        }
    }

    /// The types in `gpu fn` `def`'s signature that the GPU can't hold,
    /// already reported there.
    fn gpu_signature_types(&self, def: DefId) -> Vec<Ty> {
        let Some(sig) = self.fns.get(&def) else {
            return Vec::new();
        };
        (sig.params.iter().map(|p| self.inf.resolve(&p.ty)))
            .chain(std::iter::once(self.inf.resolve(&sig.ret)))
            .filter(|t| !gpu_item(self, t))
            .collect()
    }

    /// A `gpu fn` that reaches itself through calls: GPUs have no stack.
    fn gpu_recursion(&mut self, file: &File, calls: &HashMap<DefId, Vec<DefId>>) {
        for item in &file.items {
            let ItemKind::Fn(f) = &item.kind else {
                continue;
            };
            let Some(&start) = self.decl.get(&f.name.span.start).filter(|_| f.is_gpu) else {
                continue;
            };
            let (mut seen, mut todo) = (
                HashSet::new(),
                calls.get(&start).cloned().unwrap_or_default(),
            );
            while let Some(d) = todo.pop() {
                if d == start {
                    self.error(
                        f.name.span,
                        Code::Gpu, format!("`{}` calls itself, directly or through other `gpu fn`s: a GPU has no call stack (spec 15.1)", f.name.name),
                    );
                    break;
                }
                if seen.insert(d) {
                    todo.extend(calls.get(&d).cloned().unwrap_or_default());
                }
            }
        }
    }

    /// `items.map(f)` with `items` holding `item`s (spec 15.2): a
    /// candidate for the GPU when `f` is a `gpu fn` or a lambda that
    /// calls one; settled once the types are known (`gpu_maps`). A `sum`'s
    /// lambda may be any that fits (`x => x`), and `min` and `max` take
    /// none: they run on the GPU only when the list is there already.
    pub(crate) fn note_gpu_map(&mut self, call: Span, item: &Ty, args: &[Arg], kind: GpuCall) {
        if kind == GpuCall::MinMax || (kind == GpuCall::Keyed && args.is_empty()) {
            if args.is_empty() {
                self.gpu_candidates.push((
                    (call.start, call.end),
                    item.clone(),
                    Vec::new(),
                    Vec::new(),
                    kind,
                ));
            }
            return;
        }
        let [arg] = args else { return };
        let (mut captures, mut fields) = (Vec::new(), Vec::new());
        let ok = self.item_fn_fits(&arg.value, kind != GpuCall::Map, &mut captures, &mut fields);
        if ok {
            self.gpu_candidates.push((
                (call.start, call.end),
                item.clone(),
                captures,
                fields,
                kind,
            ));
        }
    }

    /// Whether `f`, given each item, fits the GPU: a `gpu fn`, or a lambda
    /// of one parameter (`x => …` or `.field …`) that `lambda_fits`, and
    /// that calls a `gpu fn` unless `plain` (a `filter`'s or a sum's).
    pub(crate) fn item_fn_fits(
        &self,
        f: &Expr,
        plain: bool,
        captures: &mut Vec<DefId>,
        fields: &mut Vec<(u32, u32)>,
    ) -> bool {
        let mut calls_gpu = false;
        match &f.kind {
            ExprKind::Name(id) => self
                .res
                .uses
                .get(&id.span.start)
                .is_some_and(|d| self.gpu_fns.contains(d)),
            ExprKind::Lambda { params, body } if params.len() == 1 => {
                let param = self.decl.get(&params[0].name.span.start).copied();
                self.lambda_fits(body, param, captures, &mut calls_gpu, fields)
                    && (calls_gpu || plain)
            }
            ExprKind::DotLambda(body) => {
                self.lambda_fits(body, None, captures, &mut calls_gpu, fields)
                    && (calls_gpu || plain)
            }
            _ => false,
        }
    }

    /// Whether lambda body `e` is only `param` (or the item of a dot
    /// lambda), numbers, captured names and calls to `gpu fn`s, joined by
    /// operators.
    /// `fields` gets each field of a captured record it reads, which
    /// fits when it is a number: lowering captures it as one (spec 15.2).
    fn lambda_fits(
        &self,
        e: &Expr,
        param: Option<DefId>,
        captures: &mut Vec<DefId>,
        calls_gpu: &mut bool,
        fields: &mut Vec<(u32, u32)>,
    ) -> bool {
        match &e.kind {
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) | ExprKind::It => true,
            ExprKind::Name(id) => match self.res.uses.get(&id.span.start).copied() {
                Some(d) if Some(d) == param => true,
                Some(d)
                    if matches!(
                        self.res.defs[d].kind,
                        DefKind::Local { .. } | DefKind::Param
                    ) =>
                {
                    captures.push(d);
                    true
                }
                _ => false,
            },
            ExprKind::Unary(UnaryOp::Neg | UnaryOp::Not, x) => {
                self.lambda_fits(x, param, captures, calls_gpu, fields)
            }
            // A field of the item: `p.x`, or `p.0` of a tuple.
            ExprKind::Field {
                base,
                optional: false,
                ..
            }
            | ExprKind::TupleField { base, .. } => {
                // `.x` of a dot lambda's item.
                if matches!(base.kind, ExprKind::It) {
                    return true;
                }
                let ExprKind::Name(id) = &base.kind else {
                    return false;
                };
                let d = self.res.uses.get(&id.span.start).copied();
                if param.is_some() && d == param {
                    return true;
                }
                // A field of a captured record (not of a tuple): its type
                // is checked once known (`gpu_maps`).
                let captured = d.is_some_and(|d| {
                    matches!(
                        self.res.defs[d].kind,
                        DefKind::Local { .. } | DefKind::Param
                    )
                });
                let named = matches!(e.kind, ExprKind::Field { .. });
                if captured && named {
                    fields.push((e.span.start, e.span.end));
                }
                captured && named
            }
            ExprKind::Binary(op, l, r) => {
                !matches!(
                    op,
                    BinaryOp::Default | BinaryOp::Range | BinaryOp::RangeInclusive
                ) && self.lambda_fits(l, param, captures, calls_gpu, fields)
                    && self.lambda_fits(r, param, captures, calls_gpu, fields)
            }
            ExprKind::Call { callee, args, .. } => {
                let ExprKind::Name(id) = &callee.kind else {
                    return false;
                };
                let gpu = self
                    .res
                    .uses
                    .get(&id.span.start)
                    .is_some_and(|d| self.gpu_fns.contains(d));
                *calls_gpu |= gpu;
                gpu && args.iter().all(|a| {
                    a.name.is_none()
                        && self.lambda_fits(&a.value, param, captures, calls_gpu, fields)
                })
            }
            _ => false,
        }
    }
}
