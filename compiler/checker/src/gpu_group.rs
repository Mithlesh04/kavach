// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `unsafe gpu kernel fn` (spec 15.9): a kernel run in groups, which
//! takes the group (`g: Group`) second, may make memory its group shares
//! (`gpu.group_memory<T>(n)`) and waits for its group at `gpu.barrier()`.
//! A barrier stands only where every number of the group reaches it, and
//! `gpu.run` gives the group's size: `group: 256`.

use crate::checker::Checker;
use crate::decl_info::FnSig;
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::*;
use kavach_resolver::DefId;

/// The group memory every GPU gives a group, in bytes (WebGPU's least
/// `maxComputeWorkgroupStorageSize`).
const GROUP_BYTES: u64 = 16_384;

const BARRIER_PLACE: &str = "`gpu.barrier()` stands only at the top of an unsafe kernel's body, or at the top of a `for` or `while` loop placed so: every number of the group must reach it, and in a branch some may not (spec 15.9)";

const MEMORY_PLACE: &str = "`gpu.group_memory<T>(n)` is made only in a `let` in an unsafe kernel's body itself, after any statement but not inside a branch, a loop or a block, with `n` a number written there: the GPU sets it aside before the group starts (spec 15.9)";

/// Whether `name` is one of `std.gpu`'s calls for groups.
pub(crate) fn group_name(name: &str) -> bool {
    matches!(name, "barrier" | "group_memory")
}

impl Checker<'_> {
    /// Whether `t` is `std.gpu`'s `Group`.
    fn is_group(&self, t: &Ty) -> bool {
        let group = self.res.builtin_type("std.gpu", "Group");
        matches!(self.inf.resolve(t), Ty::Adt(d, _) if Some(d) == group)
    }

    /// Whether `sig` is a kernel's run in groups: its second parameter is
    /// a `Group`.
    pub(crate) fn takes_group(&self, sig: &FnSig) -> bool {
        sig.params.get(1).is_some_and(|p| self.is_group(&p.ty))
    }

    /// An unsafe kernel's group memory: each `let` of it at the top of its
    /// body, a list it reads and sets as an `inout` one.
    pub(crate) fn group_lists(&self, f: &FnDecl) -> crate::gpu_kernel::KernelLists {
        let Some(body) = f.body.as_ref().filter(|_| f.is_unsafe) else {
            return Vec::new();
        };
        (body.stmts.iter())
            .filter_map(|s| match &s.kind {
                StmtKind::Let { pattern, value, .. } if group_call(self, value) == Some(false) => {
                    match &pattern.kind {
                        PatternKind::Binding(id) => {
                            self.decl.get(&id.span.start).map(|d| (*d, true))
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect()
    }

    /// Whether the function being checked is an unsafe kernel.
    fn in_group_kernel(&self) -> bool {
        (self.current_fn.and_then(|d| self.fns.get(&d))).is_some_and(|s| self.takes_group(s))
    }

    /// `unsafe` and `Group` in `f`'s signature: only a kernel is unsafe,
    /// and an unsafe kernel, alone, takes a `Group`, second; then its
    /// body: where its barriers and group memory stand, and how much.
    pub(crate) fn group_signature(&mut self, f: &FnDecl, def: DefId) {
        let Some(sig) = self.fns.get(&def).cloned() else {
            return;
        };
        let name = &f.name.name;
        let kernel = f.gpu_stage == GpuStage::Kernel;
        if f.is_unsafe && !kernel {
            self.error(f.name.span, Code::Gpu, format!("only a `gpu kernel fn` may be `unsafe`: it runs in groups, `unsafe gpu kernel fn {name}(i: Int32, g: Group, …)` (spec 15.9)"));
            return;
        }
        if f.is_unsafe {
            self.check_unsafe(f.name.span);
            if !self.takes_group(&sig) {
                self.error(f.name.span, Code::Gpu, format!("an `unsafe gpu kernel fn` takes its group second: `unsafe gpu kernel fn {name}(i: Int32, g: Group, …)` (spec 15.9)"));
            }
        }
        let params = f.params.iter().filter(|p| p.name.name != "self");
        for (k, (p, info)) in params.zip(&sig.params).enumerate() {
            if self.is_group(&info.ty) && !(f.is_unsafe && k == 1) {
                let why = match f.is_unsafe {
                    true => "an unsafe kernel takes its `Group` second, after the item's number",
                    false => "only an `unsafe gpu kernel fn` takes a `Group`",
                };
                self.error(p.name.span, Code::Gpu, format!("{why} (spec 15.9)"));
            }
        }
        if let (true, Some(body)) = (f.is_unsafe && kernel, &f.body) {
            self.group_body(body);
        }
    }

    /// An unsafe kernel's body: each barrier and group memory where it
    /// may stand, no `return`, and its group memory within the GPU's.
    fn group_body(&mut self, body: &Block) {
        let mut placed = Placed::default();
        placed.block(self, body, true);
        let mut found = Found::default();
        found.block(&mut body.clone());
        for (span, call) in found.calls {
            let (allowed, why) = match call {
                true => (placed.barriers.contains(&span.start), BARRIER_PLACE),
                false => (placed.memories.contains(&span.start), MEMORY_PLACE),
            };
            if !allowed {
                self.error(span, Code::Gpu, why);
            }
        }
        for span in found.leaves {
            self.error(span, Code::Gpu, "`break` or `continue` in a loop with `gpu.barrier()`: a number that leaves the loop early skips its barriers, which the rest of its group waits at (spec 15.9)");
        }
        for span in found.returns {
            self.error(span, Code::Gpu, "`return` in an unsafe kernel: a number that returns early skips the barriers after it, which the rest of its group waits at (spec 15.9)");
        }
        if let Some(span) = placed.over {
            let bytes = placed.bytes;
            self.error(span, Code::Gpu, format!("this kernel's group memory is {bytes} bytes, and every GPU gives a group {GROUP_BYTES}: make it smaller (spec 15.9)"));
        }
    }

    /// The bytes of group memory `gpu.group_memory<T>(n)` makes, when `n`
    /// is a number written there.
    fn memory_bytes(&self, e: &Expr) -> Option<u64> {
        let ExprKind::Call { args, .. } = &e.kind else {
            return None;
        };
        let n = match args.first().map(|a| &a.value.kind) {
            Some(ExprKind::Int(n)) => *n,
            _ => return None,
        };
        let t = (self.expr_types.iter().rev())
            .find(|(s, _)| *s == e.span)
            .map(|(_, t)| self.inf.resolve(t));
        let words = match t {
            Some(Ty::List(item)) => self.item_words(&item)?,
            _ => 1,
        };
        Some(n * 4 * words)
    }

    /// The 32-bit words of one item of group memory of `t`: a number or
    /// `Bool`, or a record or tuple of them.
    fn item_words(&self, t: &Ty) -> Option<u64> {
        let fields = match t {
            Ty::Tuple(ts) => ts.clone(),
            Ty::Adt(def, args) if args.is_empty() => match self.types.get(def).map(|i| &i.shape) {
                Some(crate::checker::Shape::Record(fs)) => {
                    fs.iter().map(|f| self.defaulted(&f.ty)).collect()
                }
                _ => return None,
            },
            t => vec![t.clone()],
        };
        let fits = (1..=8).contains(&fields.len()) && fields.iter().all(crate::gpu::gpu_type);
        fits.then_some(fields.len() as u64)
    }

    /// `gpu.barrier()` and `gpu.group_memory<T>(n)`: in an unsafe kernel;
    /// group memory of a type a kernel's list holds, `n` a number.
    pub(crate) fn group_call(
        &mut self,
        name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Ty {
        for a in args {
            self.value(&a.value, Some(&Ty::Prim(Prim::Int)));
        }
        let form = match name {
            "barrier" => "`gpu.barrier()`",
            _ => "`gpu.group_memory<T>(n)`",
        };
        if !self.in_group_kernel() {
            self.error(span, Code::Gpu, format!("{form} works only in an `unsafe gpu kernel fn`, whose numbers run in groups (spec 15.9)"));
        }
        if name == "barrier" {
            if !args.is_empty() {
                self.error(span, Code::Gpu, "`gpu.barrier()` takes nothing (spec 15.9)");
            }
            return Ty::Unit;
        }
        let item = match generics {
            [t] => self.lower(t, None),
            _ => Ty::Error,
        };
        let literal = matches!(args, [Arg { name: None, value: Expr { kind: ExprKind::Int(n), .. } }] if *n > 0);
        if item == Ty::Error || self.item_words(&item).is_none() || !literal {
            self.error(span, Code::Gpu, "`gpu.group_memory<T>(n)` takes the item type, a number or `Bool` or a record of 1 to 8 of them, and `n`, a number written there: `gpu.group_memory<Float32>(256)` (spec 15.9)");
        }
        Ty::List(Box::new(item))
    }

    /// `gpu.run(f, n, …, group: size)` of kernel `sig`: `group:` given
    /// for an unsafe kernel, and for no other one. Gives the arguments
    /// left for its parameters after the item's number and the group.
    pub(crate) fn run_group(&mut self, sig: &mut FnSig, args: &[Arg], span: Span) -> Vec<Arg> {
        // The item's number is gone already: the group comes first.
        let grouped = sig.params.first().is_some_and(|p| self.is_group(&p.ty));
        let mut rest = Vec::new();
        let mut given = false;
        for a in args {
            match &a.name {
                Some(n) if n.name == "group" => {
                    given = true;
                    self.check_expect(&a.value, &Ty::Prim(Prim::Int));
                }
                _ => rest.push(a.clone()),
            }
        }
        if grouped {
            sig.params.remove(0);
        }
        match (grouped, given) {
            (true, false) => self.error(span, Code::Gpu, "an `unsafe gpu kernel fn` runs in groups: give their size, `gpu.run(f, n, …, group: 256)` (spec 15.9)"),
            (false, true) => self.error(span, Code::Gpu, "`group:` is for an `unsafe gpu kernel fn`, which runs in groups; this kernel's numbers run alone (spec 15.9)"),
            _ => {}
        }
        rest
    }
}

/// Where barriers and group memory may stand: their calls' starts, and
/// the bytes of group memory.
#[derive(Default)]
struct Placed {
    barriers: Vec<u32>,
    memories: Vec<u32>,
    bytes: u64,
    /// The group memory that takes the kernel's past what a GPU gives.
    over: Option<Span>,
}

impl Placed {
    /// `b`'s statements: a barrier at its top, and with `top`, group
    /// memory too; the bodies of its loops likewise, but for memory.
    fn block(&mut self, c: &Checker<'_>, b: &Block, top: bool) {
        for s in &b.stmts {
            match &s.kind {
                StmtKind::Expr(e) if group_call(c, e) == Some(true) => {
                    self.barriers.push(e.span.start);
                }
                StmtKind::Let { value, .. } if top && group_call(c, value) == Some(false) => {
                    self.memories.push(value.span.start);
                    self.bytes += c.memory_bytes(value).unwrap_or(0);
                    if self.bytes > GROUP_BYTES {
                        self.over.get_or_insert(value.span);
                    }
                }
                StmtKind::For { body, .. } | StmtKind::While { body, .. } => {
                    self.block(c, body, false);
                }
                _ => {}
            }
        }
    }
}

/// `Some(true)` when `e` is `gpu.barrier()`, `Some(false)` when it is
/// `gpu.group_memory<T>(n)`.
pub(crate) fn group_call(c: &Checker<'_>, e: &Expr) -> Option<bool> {
    let ExprKind::Call { callee, .. } = &e.kind else {
        return None;
    };
    let ExprKind::Field { base, name, .. } = &callee.kind else {
        return None;
    };
    let gpu = crate::gpu_walk::is_module(c, base, "gpu");
    (gpu && group_name(&name.name)).then_some(name.name == "barrier")
}

/// Every call that may be a barrier or group memory, by its callee's
/// name, and every `return`; `Placed` and the checker tell them apart.
#[derive(Default)]
struct Found {
    calls: Vec<(Span, bool)>,
    returns: Vec<Span>,
    /// Each `break` and `continue` of a loop with a barrier in it.
    leaves: Vec<Span>,
    /// For each loop the walk is in, whether a barrier is in it.
    loops: Vec<bool>,
}

impl Found {
    fn block(&mut self, b: &mut Block) {
        kavach_ast::visit::walk_block(self, b);
    }
}

/// Whether a barrier is anywhere in `b`, by its callee's name.
fn barrier_in(b: &Block) -> bool {
    let mut found = Found::default();
    found.block(&mut b.clone());
    found.calls.iter().any(|(_, barrier)| *barrier)
}

impl VisitMut for Found {
    fn stmt(&mut self, s: &mut Stmt) {
        match &s.kind {
            StmtKind::For { body, .. } | StmtKind::While { body, .. } => {
                self.loops.push(barrier_in(body));
                kavach_ast::visit::walk_stmt(self, s);
                self.loops.pop();
            }
            _ => kavach_ast::visit::walk_stmt(self, s),
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Return(_) => self.returns.push(e.span),
            ExprKind::Break(_) | ExprKind::Continue(_) if self.loops.last() == Some(&true) => {
                self.leaves.push(e.span)
            }
            ExprKind::Call { callee, .. } => {
                if let ExprKind::Field { base, name, .. } = &callee.kind
                    && matches!(&base.kind, ExprKind::Name(m) if m.name == "gpu")
                    && group_name(&name.name)
                {
                    self.calls.push((e.span, name.name == "barrier"));
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}
