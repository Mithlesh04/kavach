// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu kernel fn` (spec 15.7): what one takes and gives, what its body
//! may do with its lists, and `gpu.run(f, n, …)`, which runs it once for
//! each number from 0 to `n - 1`.

use crate::checker::Checker;
use crate::gpu::{WHY, gpu_item};
use crate::gpu_walk::Walk;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashMap;

/// The most lists a kernel takes: what every GPU binds to one run.
const LISTS: usize = 6;

/// The most textures a kernel stores into: what every GPU writes at once.
const TEXTURES: usize = 4;

const RUN: &str = "`gpu.run` takes a `gpu kernel fn` by name, the count, then the kernel's other arguments: `gpu.run(move, dots.len(), dots, 0.016)` (spec 15.7)";

/// A kernel's list parameters, and whether each is `inout`.
pub(crate) type KernelLists = Vec<(DefId, bool)>;

impl Checker<'_> {
    /// Whether the function being checked is a `gpu kernel fn`, or a
    /// vertex or fragment fn reading its shared value's lists, where a
    /// list's key and length are `Int32`s (spec 15.7, 15.3).
    pub(crate) fn in_gpu_kernel(&self) -> bool {
        (self.current_fn).is_some_and(|d| {
            matches!(
                self.gpu_stages.get(&d),
                Some(GpuStage::Kernel | GpuStage::Vertex | GpuStage::Fragment)
            )
        })
    }

    /// The type of a list's key here: an `Int`, or an `Int32` in a kernel.
    pub(crate) fn list_key_type(&self) -> Ty {
        Ty::Prim(match self.in_gpu_kernel() {
            true => Prim::Int32,
            false => Prim::Int,
        })
    }

    /// The type parameter `p` of `f`, written `t`, has in its body: a
    /// kernel's first one that isn't an `Int32` has its message at the
    /// signature, so its uses get none (spec 15.7, 13.6).
    pub(crate) fn kernel_param(&self, p: &Param, f: &FnDecl, t: &Ty) -> Ty {
        let first = f.gpu_stage == GpuStage::Kernel
            && (f.params.first()).is_some_and(|q| q.name.span == p.name.span);
        match first && self.inf.resolve(t) != Ty::Prim(Prim::Int32) {
            true => Ty::Error,
            false => t.clone(),
        }
    }

    /// A kernel's signature: the item's number (`Int32`) first, then up to
    /// 6 lists, up to 4 `inout` textures and any values a `gpu fn` takes,
    /// giving nothing. Gives its list and texture parameters, for the
    /// walk over its body.
    pub(crate) fn kernel_signature(&mut self, f: &FnDecl, def: DefId) -> (KernelLists, Vec<DefId>) {
        let (mut lists, mut textures) = (Vec::new(), Vec::new());
        if f.gpu_stage != GpuStage::Kernel {
            return (lists, textures);
        }
        let Some(sig) = self.fns.get(&def).cloned() else {
            return (lists, textures);
        };
        let texture = self.builtin_ty("Texture");
        let name = &f.name.name;
        let params = f.params.iter().filter(|p| p.name.name != "self");
        for (k, (p, info)) in params.zip(&sig.params).enumerate() {
            let t = self.inf.resolve(&info.ty);
            let shown = crate::op_impls::a_shown(&self.show(&t));
            let pn = &p.name.name;
            let why = match &t {
                _ if k == 0 && (t != Ty::Prim(Prim::Int32) || p.is_inout) => format!(
                    "a `gpu kernel fn` takes the item's number first, as `{pn}: Int32`: `gpu.run` gives it each number from 0 to `n - 1` (spec 15.7)"
                ),
                _ if k == 0 => continue,
                // `Int`s and `UInt64`s, which only atomics change (15.8).
                Ty::List(item) if crate::gpu_wide::wide(&self.defaulted(item)) => {
                    if !p.is_inout {
                        format!(
                            "`{pn}` is {shown}, and a kernel takes a list of `Int`s or `UInt64`s only `inout`, for its atomics to change (spec 15.8)"
                        )
                    } else {
                        if let Some(&d) = self.decl.get(&p.name.span.start) {
                            lists.push((d, true));
                        }
                        continue;
                    }
                }
                Ty::List(item) if gpu_item(self, &self.defaulted(item)) => {
                    if let Some(&d) = self.decl.get(&p.name.span.start) {
                        lists.push((d, p.is_inout));
                    }
                    continue;
                }
                Ty::List(_) => format!(
                    "`{pn}` is {shown}, and a kernel's lists hold what a `gpu fn` takes: {WHY}"
                ),
                _ if t == texture && !p.is_inout => format!(
                    "`{pn}` is a `Texture`, and a kernel takes one only to store into it: `inout {pn}: Texture` (spec 15.7)"
                ),
                _ if t == texture => {
                    if let Some(&d) = self.decl.get(&p.name.span.start) {
                        textures.push(d);
                    }
                    continue;
                }
                _ if !gpu_item(self, &t) => format!(
                    "`{pn}` is {shown}, and a kernel takes lists and what a `gpu fn` takes: {WHY}"
                ),
                _ if p.is_inout => format!(
                    "`{pn}` is `inout`, and a kernel changes only its lists' items: take `{pn}` without `inout` (spec 15.7)"
                ),
                _ => continue,
            };
            self.error(p.name.span, Code::Gpu, why);
        }
        if sig.params.is_empty() {
            self.error(f.name.span, Code::Gpu, format!("a `gpu kernel fn` takes the item's number first: `gpu kernel fn {name}(i: Int32, …)` (spec 15.7)"));
        }
        if lists.len() > LISTS {
            let n = lists.len();
            self.error(f.name.span, Code::Gpu, format!("`{name}` takes {n} lists, and a `gpu kernel fn` takes at most {LISTS}: a GPU binds only so many to one run. Put fields used together in one list of records (spec 15.7)"));
        }
        if textures.len() > TEXTURES {
            let n = textures.len();
            self.error(f.name.span, Code::Gpu, format!("`{name}` takes {n} textures, and a `gpu kernel fn` stores into at most {TEXTURES}: a GPU writes only so many in one run (spec 15.7)"));
        }
        if self.inf.resolve(&sig.ret) != Ty::Unit {
            self.error(f.name.span, Code::Gpu, format!("a `gpu kernel fn` gives nothing: it sets items of its `inout` lists, so `{name}` has no `->` (spec 15.7)"));
        }
        (lists, textures)
    }

    /// `gpu.run(f, n, …)`: `f` a `gpu kernel fn` by name, `n` an `Int`,
    /// and the rest the kernel's parameters after the item's number, its
    /// `inout` lists places as in any call (3.9). Gives nothing.
    pub(crate) fn run_call(&mut self, args: &[Arg], span: Span) -> Ty {
        let kernel = (args.first().filter(|a| a.name.is_none()))
            .and_then(|a| match &a.value.kind {
                ExprKind::Name(id) => self.res.uses.get(&id.span.start).copied(),
                _ => None,
            })
            .filter(|d| self.gpu_stages.get(d) == Some(&GpuStage::Kernel));
        let (Some(def), Some(n)) = (kernel, args.get(1).filter(|a| a.name.is_none())) else {
            for a in args.iter().skip(1) {
                self.value(&a.value, None);
            }
            self.error(span, Code::Gpu, RUN);
            return Ty::Unit;
        };
        self.check_expect(&n.value, &Ty::Prim(Prim::Int));
        let Some(mut sig) = self.fns.get(&def).cloned() else {
            return Ty::Unit;
        };
        if !sig.params.is_empty() {
            sig.params.remove(0);
        }
        // `group:`, for a kernel run in groups (spec 15.9).
        let rest = self.run_group(&mut sig, &args[2..], span);
        let name = self.res.defs[def].name.clone();
        self.apply(&sig, HashMap::new(), &[], &rest, span, &name);
        Ty::Unit
    }
}

/// The atomics a kernel may call on an item of an `inout` list.
pub(crate) const ATOMICS: [&str; 4] =
    ["atomic_add", "atomic_min", "atomic_max", "compare_exchange"];

impl Checker<'_> {
    /// `gpu.atomic_add(xs[j], v)`, `atomic_min`, `atomic_max` and
    /// `gpu.compare_exchange(xs[j], expected, new)` (spec 15.7): in a
    /// kernel, on an item of `Int32`s or `UInt32`s, with values of its
    /// type; giving its old value, and for `compare_exchange` whether it
    /// was set too. The walk over the kernel checks the list is one of its
    /// `inout` lists.
    pub(crate) fn atomic_call(&mut self, name: &str, args: &[Arg], span: Span) -> Ty {
        let swap = name == "compare_exchange";
        let item = match args.first() {
            Some(a) => self.value(&a.value, None),
            None => Ty::Error,
        };
        let item = self.inf.resolve(&item);
        let given = if swap { "expected, new" } else { "v" };
        let form = format!("`gpu.{name}(xs[j], {given})`");
        let why = if !self.in_gpu_kernel() {
            Some(format!(
                "{form} works only in a `gpu kernel fn`, on an item of one of its `inout` lists, which many of its numbers may change at once (spec 15.7)"
            ))
        } else if !matches!(
            args.first().map(|a| &a.value.kind),
            Some(ExprKind::Index { .. })
        ) {
            Some(format!(
                "{form} takes an item of an `inout` list first (spec 15.7)"
            ))
        } else if !matches!(
            item,
            Ty::Prim(Prim::Int32 | Prim::UInt32 | Prim::Int | Prim::UInt64) | Ty::Error
        ) {
            let shown = crate::op_impls::a_shown(&self.show(&item));
            Some(format!(
                "{form} works on `Int32`s and `UInt32`s, and on `Int`s and `UInt64`s where the GPU has 64-bit atomics, and this item is {shown} (spec 15.7, 15.8)"
            ))
        } else {
            None
        };
        let want = if swap { 3 } else { 2 };
        for a in args.iter().skip(1) {
            match &item {
                Ty::Prim(Prim::Int32 | Prim::UInt32 | Prim::Int | Prim::UInt64) => {
                    self.check_expect(&a.value, &item)
                }
                _ => self.value(&a.value, None),
            };
        }
        if let Some(why) = why {
            self.error(span, Code::Gpu, why);
        } else if args.len() != want || args.iter().any(|a| a.name.is_some()) {
            self.error(
                span,
                Code::Gpu,
                format!("{form} takes {want} values, in order (spec 15.7)"),
            );
        }
        match swap {
            true => Ty::Tuple(vec![item, Ty::Prim(Prim::Bool)]),
            false => item,
        }
    }
}

impl Walk<'_> {
    /// In a kernel: `gpu.atomic_add(xs[j], v)` and the like, whose item
    /// must be of one of its `inout` lists. `false` for any other call.
    pub(crate) fn kernel_atomic(&mut self, c: &Checker<'_>, callee: &Expr, args: &[Arg]) -> bool {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        if !crate::gpu_walk::is_module(c, base, "gpu") || !ATOMICS.contains(&name.name.as_str()) {
            return false;
        }
        if let Some(Arg { value, .. }) = args.first()
            && let ExprKind::Index { base, index } = &value.kind
        {
            match self.kernel_list(c, base) {
                Some((_, true)) => self.expr(c, index),
                Some(_) => {
                    let why = "an item of a list that isn't `inout`: a kernel's atomics change an item of one of its `inout` lists (spec 15.7)";
                    self.errors.push((
                        value.span,
                        format!("`gpu.{}` can't change {why}", name.name),
                    ));
                }
                None => self.expr(c, value),
            }
        }
        for a in args.iter().skip(1) {
            self.expr(c, &a.value);
        }
        true
    }

    /// The kernel list that `e` names, and whether it is `inout`; or a
    /// list of a draw's shared value, `w.lights`, never `inout` (15.3).
    fn kernel_list(&self, c: &Checker<'_>, e: &Expr) -> Option<(DefId, bool)> {
        let (id, field) = match &e.kind {
            ExprKind::Name(id) => (id, None),
            ExprKind::Field { base, name, .. } => match &base.kind {
                ExprKind::Name(id) => (id, Some(&name.name)),
                _ => return None,
            },
            _ => return None,
        };
        let def = c.res.uses.get(&id.span.start)?;
        match field {
            None => self.lists.iter().find(|(d, _)| d == def).copied(),
            Some(n) => (self.fields.iter())
                .any(|(d, f)| d == def && f == n)
                .then_some((*def, false)),
        }
    }

    /// In a kernel: `xs[j]` and `xs.len()` of one of its lists, which it
    /// may read, and the list itself, which it can't give on. `false` for
    /// anything else.
    pub(crate) fn kernel_read(&mut self, c: &Checker<'_>, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Index { base, index }
                if plain(index) && self.kernel_list(c, base).is_some() =>
            {
                self.expr(c, index);
                true
            }
            ExprKind::Call { callee, args, .. } if args.is_empty() => {
                matches!(&callee.kind, ExprKind::Field { base, name, .. } if name.name == "len" && self.kernel_list(c, base).is_some())
            }
            ExprKind::Name(id) if self.kernel_list(c, e).is_some() => {
                let n = &id.name;
                self.errors.push((e.span, format!("`{n}` is a list, and a kernel only reads its items, `{n}[j]`, and its length, `{n}.len()`, and sets the items of an `inout` one (spec 15.7)")));
                true
            }
            ExprKind::Field { name, .. } if self.kernel_list(c, e).is_some() => {
                let n = &name.name;
                self.errors.push((e.span, format!("`{n}` is a list of the draw's shared value, and a vertex or fragment fn only reads its items, `.{n}[j]`, and its length, `.{n}.len()` (spec 15.3)")));
                true
            }
            _ => false,
        }
    }

    /// In a kernel: `xs[j] = v`, of an `inout` list. `false` when `target`
    /// isn't an item of one of its lists.
    pub(crate) fn kernel_write(&mut self, c: &Checker<'_>, target: &Expr) -> bool {
        let ExprKind::Index { base, index } = &target.kind else {
            return false;
        };
        // Only atomics change an item of `Int`s or `UInt64`s (spec 15.8).
        if let Some(t) = self.types.get(&(target.span.start, target.span.end))
            && crate::gpu_wide::wide(t)
            && self.kernel_list(c, base).is_some()
        {
            let why = "an item of a list of `Int`s or `UInt64`s in a kernel is changed only by atomics, `gpu.atomic_max(xs[j], v)` (spec 15.8)";
            self.errors.push((target.span, why.to_string()));
            return true;
        }
        match self.kernel_list(c, base) {
            Some((_, true)) if plain(index) => self.expr(c, index),
            // A list that isn't `inout` can't change, as any parameter
            // (3.9), nor a list of a draw's shared value (15.3): the
            // checker says so.
            Some(_) if plain(index) => {}
            _ => return false,
        }
        true
    }
}

/// A key that is one number: not `#k`, a slice or several keys.
fn plain(index: &Expr) -> bool {
    !matches!(
        index.kind,
        ExprKind::FromEnd(_) | ExprKind::Part { .. } | ExprKind::Tuple(_) | ExprKind::Dims(_)
    )
}
