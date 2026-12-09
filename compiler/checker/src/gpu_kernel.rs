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

const RUN: &str = "`gpu.run` takes a `gpu kernel fn` by name, the count, then the kernel's other arguments: `gpu.run(move, dots.len(), dots, 0.016)` (spec 15.7)";

/// A kernel's list parameters, and whether each is `inout`.
pub(crate) type KernelLists = Vec<(DefId, bool)>;

impl Checker<'_> {
    /// Whether the function being checked is a `gpu kernel fn`, where a
    /// list's key and length are `Int32`s (spec 15.7).
    pub(crate) fn in_gpu_kernel(&self) -> bool {
        (self.current_fn).is_some_and(|d| self.gpu_stages.get(&d) == Some(&GpuStage::Kernel))
    }

    /// The type of a list's key here: an `Int`, or an `Int32` in a kernel.
    pub(crate) fn list_key_type(&self) -> Ty {
        Ty::Prim(match self.in_gpu_kernel() {
            true => Prim::Int32,
            false => Prim::Int,
        })
    }

    /// A kernel's signature: the item's number (`Int32`) first, then up to
    /// 6 lists and any values a `gpu fn` takes, giving nothing. Gives its
    /// list parameters, for the walk over its body.
    pub(crate) fn kernel_signature(&mut self, f: &FnDecl, def: DefId) -> KernelLists {
        let mut lists = Vec::new();
        if f.gpu_stage != GpuStage::Kernel {
            return lists;
        }
        let Some(sig) = self.fns.get(&def).cloned() else {
            return lists;
        };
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
                Ty::List(item) if gpu_item(self, &self.defaulted(item)) => {
                    if let Some(&d) = self.decl.get(&p.name.span.start) {
                        lists.push((d, p.is_inout));
                    }
                    continue;
                }
                Ty::List(_) => format!(
                    "`{pn}` is {shown}, and a kernel's lists hold what a `gpu fn` takes: {WHY}"
                ),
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
        if self.inf.resolve(&sig.ret) != Ty::Unit {
            self.error(f.name.span, Code::Gpu, format!("a `gpu kernel fn` gives nothing: it sets items of its `inout` lists, so `{name}` has no `->` (spec 15.7)"));
        }
        lists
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
        let name = self.res.defs[def].name.clone();
        self.apply(&sig, HashMap::new(), &[], &args[2..], span, &name);
        Ty::Unit
    }
}

impl Walk<'_> {
    /// The kernel list that `e` names, and whether it is `inout`.
    fn kernel_list(&self, c: &Checker<'_>, e: &Expr) -> Option<(DefId, bool)> {
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = c.res.uses.get(&id.span.start)?;
        self.lists.iter().find(|(d, _)| d == def).copied()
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
            _ => false,
        }
    }

    /// In a kernel: `xs[j] = v`, of an `inout` list. `false` when `target`
    /// isn't an item of one of its lists.
    pub(crate) fn kernel_write(&mut self, c: &Checker<'_>, target: &Expr) -> bool {
        let ExprKind::Index { base, index } = &target.kind else {
            return false;
        };
        match self.kernel_list(c, base) {
            Some((_, true)) if plain(index) => self.expr(c, index),
            // A list that isn't `inout` can't change, as any parameter
            // (3.9): the checker says so.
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
