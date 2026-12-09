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
    /// program's own code: a worker per core when the program has a
    /// `spawn cores` (spec 9.8), and each `Drop` type's `drop`.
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
        if spawns_on_cores(&self.c.file) {
            out.push(Stmt::Expr(ir::Expr {
                kind: K::Rt(RtOp::TaskParallel, Vec::new()),
                ty: Type::Unit,
                line: 1,
            }));
        }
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
        let mut found: Vec<(kavach_resolver::DefId, Vec<Type>, u32)> = (self.shapes.adts.iter())
            .filter(|((def, args), _)| !args.is_empty() && self.c.drop_types.contains(def))
            .map(|((def, args), id)| (*def, args.clone(), *id))
            .filter(|(_, _, id)| !self.drop_records.contains(id))
            .collect();
        found.sort_by_key(|f| f.2);
        let mut out = Vec::new();
        for (def, args, id) in found {
            let Some(f) = self
                .generic_methods
                .get(&(def, "drop".to_string()))
                .copied()
            else {
                continue;
            };
            let subst = self
                .type_generics(def)
                .into_iter()
                .zip(args.iter().copied())
                .collect();
            let fid = self.instance(def, f, args, subst, Some(Owner::Adt(def)));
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

/// Whether `file` has a `spawn cores` anywhere.
fn spawns_on_cores(file: &kavach_ast::File) -> bool {
    struct Find(bool);
    impl kavach_ast::visit::VisitMut for Find {
        fn expr(&mut self, e: &mut kavach_ast::Expr) {
            let cores = kavach_ast::SpawnKind::Cores;
            self.0 |= matches!(e.kind, kavach_ast::ExprKind::Spawn(k, ..) if k == cores);
            kavach_ast::visit::walk_expr(self, e);
        }
    }
    let mut find = Find(false);
    kavach_ast::visit::walk_file(&mut find, &mut file.clone());
    find.0
}
