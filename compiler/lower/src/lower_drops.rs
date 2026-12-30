// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Drop` (spec 6.1): at its start, a program registers each type's
//! `drop` with the runtime (`DropRegister`), which runs it when a value's
//! last holder ends (`runtime/native/src/rt_drops.rs`). `drop_scopes.rs`
//! decides where holders end.

use crate::lower::{Lowered, Lowerer, Owner};
use kavach_ast::Span;
use kavach_checker::Ty;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// What the start of the entry function sets up, before the
    /// program's own code: how many cores it may use, its GPUs, and each
    /// `Drop` type's `drop`. Its workers come later (`start_workers`).
    pub(crate) fn program_start(&mut self) -> Lowered<Vec<Stmt>> {
        let at = |kind, ty| ir::Expr { kind, ty, line: 1 };
        let mut out = Vec::new();
        // `[run] cores` (spec 4.9) and `gpu` (15.2), before anything asks.
        let run = &self.c.config.run;
        if run.cores.is_some() || run.on_cpu() || run.threads.is_some() {
            let n = at(K::Int(run.cores.unwrap_or(0).into()), Type::I64);
            let cpu = at(K::Int(run.on_cpu().into()), Type::I64);
            let threads = at(K::Int(run.threads.unwrap_or(0).into()), Type::I64);
            out.insert(
                0,
                Stmt::Expr(at(K::Rt(RtOp::RunCores, vec![n, cpu, threads]), Type::Unit)),
            );
        }
        // Every GPU the code names by number, and `[run] gpu`'s (15.6).
        out.extend(self.gpu_start(run.gpu.as_deref()));
        out.extend(self.drop_registrations()?);
        out.extend(self.display_registrations()?);
        Ok(out)
    }

    /// What built the program, as text inside it, which it answers
    /// `--version` with when `[build] version_flag` says, and which
    /// runtime operations it was compiled for (spec 10.5). It is the
    /// entry's first statement, put there after the passes (`passes.rs`):
    /// before any other op, as a runtime library from another Kavach would
    /// get that op wrong (`[log]` settings crashed one, 2026-12-10).
    pub(crate) fn version_check(&mut self) -> Stmt {
        let (text, flag) = self.c.program_version();
        let at = |kind, ty| ir::Expr { kind, ty, line: 1 };
        let text = at(K::Str(kavach_driver::marked(&text)), self.str_type());
        let flag = at(K::Bool(flag), Type::Bool);
        let ops = at(K::Int(i128::from(RtOp::FINGERPRINT)), Type::I64);
        Stmt::Expr(at(
            K::Rt(RtOp::CliVersion, vec![text, flag, ops]),
            Type::Unit,
        ))
    }

    /// Keeps the `Drop` values that `stmts[from..]`, one statement of the
    /// program, makes without a name to its end (spec 6.1,
    /// `kavach_passes::drop_scopes::hold_temps`).
    pub(crate) fn hold_temps(&mut self, stmts: &mut Vec<Stmt>, from: usize) {
        if self.c.drop_types.is_empty() {
            return;
        }
        let mut locals = std::mem::take(&mut self.locals);
        let holds = |t: Type| self.kept_may_hold_drop(t);
        kavach_passes::drop_scopes::hold_temps(stmts, from, &mut locals, &holds);
        self.locals = locals;
    }

    /// `value`, which a `with` copies: a `Drop` value, and one made there
    /// without a name that holds one, is marked for `hold_temps`, so it
    /// isn't changed in place and its `drop` runs (`d = d with { … }`).
    pub(crate) fn kept_base(&self, value: ir::Expr) -> ir::Expr {
        let kept = match value.kind {
            K::GetField(..) | K::Index(..) | K::Unwrap(_) => false,
            K::Local(_) | K::Move(_) => {
                (self.shapes.def_of(value.ty)).is_some_and(|d| self.c.drop_types.contains(&d))
            }
            _ => !self.c.drop_types.is_empty() && self.kept_may_hold_drop(value.ty),
        };
        match kept {
            true => kavach_passes::drop_scopes::marked_base(value),
            false => value,
        }
    }

    /// `value`, which a built-in method, a slice or a loop reads: one made
    /// there without a name that holds a `Drop` value lives to its
    /// statement's end, whatever the reading becomes (`doors().len()`).
    pub(crate) fn kept_receiver(&self, value: ir::Expr) -> ir::Expr {
        let made = !matches!(
            value.kind,
            K::Local(_) | K::Move(_) | K::GetField(..) | K::Index(..) | K::Unwrap(_)
        );
        let holds = matches!(
            self.shapes.shape(value.ty),
            Some(Shape::List(_) | Shape::Set(_) | Shape::Map(..) | Shape::Optional(_))
        );
        match made && holds {
            true => self.kept_base(value),
            false => value,
        }
    }

    /// The statements that register each `Drop` type's `drop`, for the
    /// start of the entry function; notes the types (`drop_records`).
    pub(crate) fn drop_registrations(&mut self) -> Lowered<Vec<Stmt>> {
        let mut defs: Vec<_> = self.c.drop_types.iter().copied().collect();
        defs.sort_unstable();
        let mut out = Vec::new();
        for def in defs {
            // A generic type's `drop` is made per instance, once the
            // program has made them (`generic_drop_registrations`).
            let key = (Owner::Adt(def), "drop".to_string());
            let Some(&fid) = self.method_ids.get(&key) else {
                continue;
            };
            let span = Span::new(0, 0);
            let ty = self.kir_type(&Ty::Adt(def, Vec::new()), span)?;
            let Type::Ref(id) = ty else { continue };
            let fn_ty = self.shapes_intern(Shape::Func(vec![ty], Type::Unit, None));
            let closure = self.function_value(fid, fn_ty, span)?;
            self.drop_records.push(id);
            let code = ir::Expr {
                kind: K::Int(i128::from(id)),
                ty: Type::I64,
                line: 1,
            };
            out.push(Stmt::Expr(ir::Expr {
                kind: K::Rt(RtOp::DropRegister, vec![code, closure]),
                ty: Type::Unit,
                line: 1,
            }));
        }
        Ok(out)
    }

    /// The registrations of each instance of a generic `Drop` type the
    /// program made (`Box<Int>`) and that isn't registered yet: its `drop`,
    /// made for those type arguments. Making one may make more instances,
    /// so the caller asks again until none is left.
    pub(crate) fn generic_drop_registrations(&mut self) -> Lowered<Vec<Stmt>> {
        let mut found: Vec<(kavach_resolver::DefId, u32)> = (self.shapes.adts.iter())
            .filter(|((def, args), _)| !args.is_empty() && self.c.drop_types.contains(def))
            .map(|((def, _), id)| (*def, *id))
            .filter(|(_, id)| !self.drop_records.contains(id))
            .collect();
        found.sort_by_key(|f| f.1);
        let mut out = Vec::new();
        for (def, id) in found {
            let Some(fid) = self.served(def, Type::Ref(id), "drop") else {
                continue;
            };
            let ty = Type::Ref(id);
            let fn_ty = self.shapes_intern(Shape::Func(vec![ty], Type::Unit, None));
            let closure = self.function_value(fid, fn_ty, Span::new(0, 0))?;
            self.drop_records.push(id);
            let code = ir::Expr {
                kind: K::Int(i128::from(id)),
                ty: Type::I64,
                line: 1,
            };
            out.push(Stmt::Expr(ir::Expr {
                kind: K::Rt(RtOp::DropRegister, vec![code, closure]),
                ty: Type::Unit,
                line: 1,
            }));
        }
        Ok(out)
    }
}

/// Gives the program a worker per core (`TaskParallel`, spec 9.8) when a
/// function it reaches from `roots`, its entry first, has a `spawn cores`;
/// gives whether one has. With several workers every `Shared` read copies
/// its value (decision 0052), so a module that is loaded and never run
/// mustn't ask for them. Only once the program has all its functions:
/// what a `drop`, a handler or a function value calls counts too.
pub(crate) fn start_workers(functions: &mut [ir::Function], roots: &[ir::FuncId]) -> bool {
    let reached = kavach_passes::prune::reached(functions, roots);
    let cores = (functions.iter().zip(reached))
        .any(|(f, reached)| reached && kavach_kir::walk::any_in_block(&f.body, &mut on_cores));
    if cores && let Some(entry) = functions.get_mut(roots[0] as usize) {
        let first = entry.body.stmts.first();
        // After `[run] cores`, which says how many, and before all else:
        // the first op that takes a turn makes the scheduler.
        let at = first.is_some_and(
            |s| matches!(s, Stmt::Expr(e) if matches!(e.kind, K::Rt(RtOp::RunCores, _))),
        );
        let start = ir::Expr {
            kind: K::Rt(RtOp::TaskParallel, Vec::new()),
            ty: Type::Unit,
            line: 1,
        };
        entry.body.stmts.insert(usize::from(at), Stmt::Expr(start));
    }
    cores
}

/// Whether `e` spawns a task that may run on another core: any kind but a
/// coroutine (0, or none said) and a thread (1) (`lower_tasks.rs`).
fn on_cores(e: &ir::Expr) -> bool {
    matches!(&e.kind, K::Rt(RtOp::TaskSpawn, args)
        if args.get(1).is_some_and(|kind| !matches!(kind.kind, K::Int(0 | 1))))
}

#[cfg(test)]
mod tests {
    use kavach_kir::ir::{ExprKind, Program, Stmt};
    use kavach_kir::{RtOp, walk};
    use kavach_passes::PassSet;

    const HEAVY: &str = "fn heavy() -> Int {
    const t = spawn cores { 41 }
    (t.wait() catch 0) + 1
}

";

    /// Whether `rest`, which has `heavy` too, starts workers on every core.
    fn workers(rest: &str, exports: &[&str], passes: &str) -> bool {
        let src = format!("{HEAVY}{rest}");
        let c = kavach_driver::compile(&src, "main.kav", Default::default());
        assert!(!c.has_errors(), "{rest}: {:?}", c.messages);
        let set = PassSet::parse(passes).expect(passes);
        let p = crate::lower::lower_passes(&c, exports, set).expect("lowers");
        assert_eq!(starts(&p), p.cores, "{rest}");
        p.cores
    }

    fn starts(p: &Program) -> bool {
        p.functions.iter().any(|f| {
            walk::any_in_block(&f.body, &mut |e| {
                matches!(e.kind, ExprKind::Rt(RtOp::TaskParallel, _))
            })
        })
    }

    #[test]
    fn workers_start_only_when_the_program_reaches_a_spawn_cores() {
        let drop = "type Held: Drop {
    n: Int

    fn drop(self) {
        print(heavy())
    }
}

fn main() {
    const h = Held(n: 1)
    print(h.n)
}
";
        let table = [
            ("never called", "fn main() {\n    print(1)\n}\n", false),
            (
                "called only by a function nothing calls",
                "fn unused() -> Int {\n    heavy()\n}\n\nfn main() {\n    print(1)\n}\n",
                false,
            ),
            (
                "another kind of task",
                "fn main() {\n    const t = spawn { 1 }\n    const u = spawn thread { 2 }\n    print((t.wait() catch 0) + (u.wait() catch 0))\n}\n",
                false,
            ),
            ("direct", "fn main() {\n    print(heavy())\n}\n", true),
            ("top-level code", "print(heavy())\n", true),
            (
                "a constant",
                "const start = heavy()\n\nfn main() {\n    print(start)\n}\n",
                true,
            ),
            (
                "a function value",
                "fn run(f: fn() -> Int) -> Int {\n    f()\n}\n\nfn main() {\n    const jobs = [heavy]\n    print(run(jobs[0]))\n}\n",
                true,
            ),
            (
                "a lambda in a record",
                "type Job {\n    run: fn(Int) -> Int\n}\n\nfn main() {\n    const job = Job(run: n => n + heavy())\n    print(job.run(1))\n}\n",
                true,
            ),
            (
                "an interface's method",
                "interface Work {\n    fn go(self) -> Int\n}\n\ntype Big: Work {\n    n: Int\n\n    fn go(self) -> Int {\n        self.n + heavy()\n    }\n}\n\nfn all(w: [Work]) -> Int {\n    w[0].go()\n}\n\nfn main() {\n    print(all([Big(n: 1)]))\n}\n",
                true,
            ),
            ("a `drop`", drop, true),
            (
                "a generic type's `drop`",
                "type Held<T>: Drop {\n    item: T\n\n    fn drop(self) {\n        print(heavy())\n    }\n}\n\nfn main() {\n    const h = Held(item: 1)\n    print(h.item)\n}\n",
                true,
            ),
            (
                "a generic function",
                "fn twice<T>(x: T) -> (T, Int) {\n    (x, heavy())\n}\n\nfn main() {\n    print(twice(\"a\"))\n}\n",
                true,
            ),
            (
                "an agent's handler",
                "capability Pay {\n    fn refund(n: Int) -> Int {\n        n\n    }\n}\n\nagent Desk {\n    can Pay\n\n    on all(n: Int) -> Int ! Error {\n        n + heavy()\n    }\n}\n\nfn main() ! Error {\n    const desk = Desk.start()\n    print(try desk.all(1))\n}\n",
                true,
            ),
            (
                "a capability's method",
                "capability Pay {\n    fn refund(n: Int) -> Int {\n        n + heavy()\n    }\n}\n\nagent Desk {\n    can Pay\n\n    on all(n: Int) -> Int ! Error {\n        try Pay.refund(n)\n    }\n}\n\nfn main() ! Error {\n    const desk = Desk.start()\n    print(try desk.all(1))\n}\n",
                true,
            ),
            (
                "a task of another kind",
                "fn main() {\n    const t = spawn heavy()\n    print(t.wait() catch 0)\n}\n",
                true,
            ),
        ];
        for (name, src, want) in table {
            for passes in ["", "none"] {
                assert_eq!(workers(src, &[], passes), want, "{name}, passes {passes:?}");
            }
        }
    }

    #[test]
    fn a_librarys_export_counts_as_reached() {
        let src = "pub fn sum() -> Int {\n    heavy()\n}\n";
        assert!(workers(src, &["sum"], ""));
        assert!(!workers(src, &[], ""));
    }

    /// `std.http`'s server spawns on cores; a program that only asks, or
    /// only names one of its types, has no server (spec 9.8).
    #[test]
    fn a_module_loaded_for_something_else_starts_no_workers() {
        let quiet = "use std.http\n\nfn main() {\n    print(http.percent_encode(\"a b\"))\n}\n";
        assert!(!workers(quiet, &[], ""));
        let serving = "use std.http\nuse std.net\n\nfn main() ! Error {\n    const l = try net.listen(\"127.0.0.1:0\")\n    try http.serve(l, _req => http.text(200, \"ok\"))\n}\n";
        assert!(workers(serving, &[], ""));
    }

    /// `[run] cores` says how many, so it comes before the workers start.
    #[test]
    fn workers_start_before_the_programs_own_code() {
        let src = format!("{HEAVY}fn main() {{\n    print(heavy())\n}}\n");
        let mut c = kavach_driver::compile(&src, "main.kav", Default::default());
        c.config.run.cores = Some(4);
        let set = PassSet::parse("none").expect("passes");
        let p = crate::lower::lower_passes(&c, &[], set).expect("lowers");
        let ops = |f: &kavach_kir::ir::Function| -> Vec<RtOp> {
            (f.body.stmts.iter())
                .filter_map(|s| match s {
                    Stmt::Expr(e) => match &e.kind {
                        ExprKind::Rt(op, _) => Some(*op),
                        _ => None,
                    },
                    _ => None,
                })
                .collect()
        };
        let started = (p.functions.iter().map(ops)).find(|o| o.contains(&RtOp::TaskParallel));
        let started = started.expect("starts workers");
        let at = |op| started.iter().position(|o| *o == op);
        assert!(at(RtOp::RunCores) < at(RtOp::TaskParallel), "{started:?}");
        assert!(at(RtOp::RunCores).is_some(), "{started:?}");
    }
}
