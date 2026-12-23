// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering one function (split from `lower.rs`): its parameters, with
//! `self` and the types of a generic instance, its body, and the checks
//! its contracts make.

use crate::lower::{Lowered, Lowerer, Owner};
use kavach_ast as ast;
use kavach_kir::ir::{self, Stmt, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn function(
        &mut self,
        f: &'a ast::FnDecl,
        owner: Option<Owner>,
    ) -> Lowered<ir::Function> {
        if let Some(library) = &f.c_library {
            return self.c_function(f, library);
        }
        let ret = match &f.ret {
            Some(t) => self.written_type(t)?,
            None => Type::Unit,
        };
        self.start_function(ret);
        let mut params = Vec::new();
        let written_self = self.collection_self(f);
        for p in &f.params {
            let ty = match (&p.ty, &owner, written_self) {
                // A callback to a library loaded while running: the
                // function's address (`loaded_body`).
                (Some(t), _, _)
                    if f.c_loaded.is_some() && matches!(t.kind, ast::TypeKind::Fn { .. }) =>
                {
                    Type::I64
                }
                (Some(t), _, _) | (None, _, Some(t)) => self.written_type(t)?,
                (None, Some(owner), None) => self.owner_type(owner, p.name.span)?,
                (None, None, None) => {
                    return Err(self.unsupported("`self` outside a type", p.name.span));
                }
            };
            let local = self.new_local(ty);
            if p.ty.is_none() {
                self.self_local = Some(local);
            }
            self.bind(&p.name, local);
            params.push(local);
        }
        // A hook's id, which each call passes (spec 3.11).
        self.hook_site = f.is_hook.then(|| self.new_local(Type::I64));
        params.extend(self.hook_site);
        let mut body = ir::Block::default();
        // A release build checks only some contracts (spec 7.4).
        let (requires, ensures): (&'a [ast::Expr], &'a [ast::Expr]) = match self.checks_contracts(f)
        {
            true => (&f.requires, &f.ensures),
            false => (&[], &[]),
        };
        for r in requires {
            let cond = self.expr(r)?;
            body.stmts.push(Stmt::Check {
                cond,
                message: format!("contract failed: require {}", self.text(r.span)),
                line: self.line(r.span),
            });
        }
        // A function of a library loaded while running (spec 10.7).
        if let (Some(loaded), Some(Owner::Adt(def))) = (f.c_loaded, &owner) {
            let made = self.loaded_body(f, loaded, *def, &params, ret)?;
            body.stmts.extend(made.stmts);
            body.value = made.value;
            return Ok(ir::Function {
                name: format!("method {}", f.name.name),
                params,
                ret,
                locals: self.locals.clone(),
                names: self.local_names.clone(),
                body,
                line: self.line(f.name.span),
                fails: f.errors.is_some(),
                external: None,
                variadic: false,
            });
        }
        let Some(ast_body) = &f.body else {
            return Err(self.unsupported("functions without a body", f.name.span));
        };
        let line = self.line(ast_body.span);
        self.start_group_kernel(f);
        if ensures.is_empty() {
            self.block_into(ast_body, ret != Type::Unit, &mut body)?;
            self.end_group_kernel(&mut body, line);
            if let Some(v) = body.value.take() {
                let v = self.coerce(*v, ret)?;
                body.value = Some(Box::new(v));
            }
        } else {
            let result = self.new_local(ret);
            self.result = Some(result);
            self.ensures = ensures;
            let mut inner = ir::Block::default();
            self.block_into(ast_body, ret != Type::Unit, &mut inner)?;
            self.end_group_kernel(&mut inner, line);
            if let Some(v) = inner.value.take() {
                let v = self.coerce(*v, ret)?;
                inner.value = Some(Box::new(v));
            }
            body.stmts.push(Stmt::Let(
                result,
                ir::Expr {
                    kind: ir::ExprKind::Block(inner),
                    ty: ret,
                    line,
                },
            ));
            self.ensure_checks(&mut body.stmts)?;
            body.value = Some(Box::new(self.local_expr(result, line)));
        }
        let name = match &owner {
            // `std.vec`'s methods say so: on the GPU, the WGSL backend gives
            // them WGSL's own operations (spec 14.28).
            Some(Owner::Adt(def)) if self.declared_in_std_vec(*def) => {
                let ty = &self.c.resolution.defs[*def].name;
                format!("std.vec {ty}.{}", f.name.name)
            }
            // `std.random`'s keys: on the GPU, the WGSL backend writes their
            // methods and `gpu fn`s itself (decision 0181).
            Some(Owner::Adt(def)) if self.def_in_std_random(*def) => {
                let ty = &self.c.resolution.defs[*def].name;
                format!("std.random {ty}.{}", f.name.name)
            }
            // `std.gpu`'s: a texture's `sample`, `sample_dir` and `sample_compare` stay
            // calls in a `gpu fn`, which the WGSL backend gives WGSL's
            // own (spec 15.3).
            Some(Owner::Adt(def)) if self.declared_in(*def, "std/gpu.kav") => {
                let ty = &self.c.resolution.defs[*def].name;
                format!("std.gpu {ty}.{}", f.name.name)
            }
            Some(_) => format!("method {}", f.name.name),
            None if f.is_gpu && self.in_std_random(f.name.span.start) => {
                format!("std.random {}", f.name.name)
            }
            // `std.math.fwidth`, which the WGSL backend gives WGSL's own
            // (spec 15.3).
            None if f.name.name == "fwidth" && self.declared_in_std_math(f) => {
                "std.math fwidth".to_string()
            }
            None => f.name.name.clone(),
        };
        // `inout` parameters go back with the value (spec 3.9).
        let inout: Vec<ir::Local> = f
            .params
            .iter()
            .zip(&params)
            .filter(|(p, _)| p.is_inout)
            .map(|(_, l)| *l)
            .collect();
        let ret = self.returns_inout(&mut body, &inout, ret, f.errors.is_some(), line);
        Ok(ir::Function {
            name,
            params,
            ret,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line: self.line(f.name.span),
            fails: f.errors.is_some(),
            external: None,
            variadic: false,
        })
    }
}

impl Lowerer<'_> {
    /// Whether `f`'s `require` and `ensure` are checked (spec 7.4): in
    /// every build but `kavach build --release`, which checks those of
    /// `pub` functions with `contracts = "public"`, and none with `"none"`.
    fn checks_contracts(&self, f: &ast::FnDecl) -> bool {
        use kavach_driver::Contracts;
        match self.c.contracts {
            Contracts::All => true,
            Contracts::Public => self.pub_fns.contains(&f.name.span.start),
            Contracts::None => false,
        }
    }

    /// Whether type `def` is declared in `std.vec` (spec 14.28).
    pub(crate) fn declared_in_std_vec(&self, def: kavach_resolver::DefId) -> bool {
        self.declared_in(def, "std/vec.kav")
    }

    /// Whether type `def` is declared in the file at `path`.
    fn declared_in(&self, def: kavach_resolver::DefId, path: &str) -> bool {
        let Some(span) = self.c.resolution.defs[def].span else {
            return false;
        };
        let file = (self.c.files.iter())
            .filter(|f| f.start <= span.start)
            .max_by_key(|f| f.start);
        file.is_some_and(|f| f.path == path)
    }

    /// Whether the code at `start` is in one of `std.random`'s files.
    fn in_std_random(&self, start: u32) -> bool {
        let file = (self.c.files.iter())
            .filter(|f| f.start <= start)
            .max_by_key(|f| f.start);
        file.is_some_and(|f| f.path == "std/random.kav" || f.path.starts_with("std/random/"))
    }

    /// Whether type `def` is declared in `std.random` (its `Key`).
    fn def_in_std_random(&self, def: kavach_resolver::DefId) -> bool {
        (self.c.resolution.defs[def].span).is_some_and(|s| self.in_std_random(s.start))
    }

    /// Whether function `f` is declared in `std/math.kav`.
    fn declared_in_std_math(&self, f: &ast::FnDecl) -> bool {
        let start = f.name.span.start;
        let file = (self.c.files.iter())
            .filter(|file| file.start <= start)
            .max_by_key(|file| file.start);
        file.is_some_and(|file| file.path == "std/math.kav")
    }
}

/// Where the name of each `pub` function and method of `items` starts:
/// the functions whose contracts a release build checks (spec 7.4).
pub(crate) fn pub_fns(items: &[ast::Item], out: &mut std::collections::HashSet<u32>) {
    use ast::ItemKind;
    for item in items {
        match &item.kind {
            ItemKind::Fn(f) if item.is_pub => {
                out.insert(f.name.span.start);
            }
            ItemKind::Type(t) => {
                if let ast::TypeBody::Record(r) = &t.body {
                    pub_fns(&r.methods, out);
                }
            }
            ItemKind::Interface(i) => pub_fns(&i.methods, out),
            ItemKind::Extend(e) => pub_fns(&e.methods, out),
            ItemKind::Capability(c) => pub_fns(&c.methods, out),
            _ => {}
        }
    }
}
