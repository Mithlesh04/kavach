// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Capabilities whose methods have bodies, in native code (spec 8.2). The
//! capability is one more type that implements it, with no value: a
//! variant of `impl_union` with no fields. `start` holds it when no
//! implementation is given, and only a guarded call (`lower_guard.rs`)
//! reaches a body, as the capability has no methods of its own in
//! `method_ids`. A native test (spec 11.8) is built without the bodies.

use crate::lower::{Lowered, Lowerer, Owner};
use crate::lower_agents::{Synth, expr};
use kavach_ast::{CapabilityDecl, ItemKind};
use kavach_kir::ir::{self, Block, ExprKind as K, FuncId, Stmt, Type};
use kavach_resolver::DefId;

impl<'a> Lowerer<'a> {
    /// Registers the bodies of `cap`'s methods.
    pub(crate) fn add_own_bodies(&mut self, def: DefId, cap: &'a CapabilityDecl) {
        let in_test = self.in_native_test();
        for m in &cap.methods {
            let ItemKind::Fn(f) = &m.kind else { continue };
            if f.body.is_none() || !f.generics.is_empty() {
                continue;
            }
            let fid = self.fns.len() as FuncId;
            self.fns.push((Some(f), Some(Owner::Adt(def))));
            let method = f.name.name.clone();
            if in_test {
                let (cap, method) = (def, method.clone());
                self.agents.synth.insert(fid, Synth::NoBody { cap, method });
            }
            self.agents.bodies.insert((def, method), fid);
        }
    }

    /// Whether `cap`'s methods have bodies.
    pub(crate) fn has_bodies(&self, cap: DefId) -> bool {
        (self.agents.caps.iter()).any(|(d, c)| *d == cap && c.has_bodies())
    }

    /// `cap`'s own implementation, as a value of its union `ty`.
    pub(crate) fn own_impl(&self, cap: DefId, ty: Type, line: u32) -> ir::Expr {
        let variant = self.impls(cap).iter().position(|d| *d == cap);
        let variant = variant.unwrap_or_default() as u32;
        let fields = Vec::new();
        expr(K::Record { variant, fields }, ty, line)
    }

    /// The function in place of the body of `cap.method` in a native test:
    /// it refuses the call, and says what to do.
    pub(crate) fn no_body_fn(&mut self, cap: DefId, method: &str) -> Lowered<ir::Function> {
        let decl = self.cap_method(cap, method, self.def_span(cap))?;
        let (ret, err) = self.signature(decl)?;
        self.start_function(ret);
        let line = self.line(decl.name.span);
        let mut params = Vec::new();
        for p in &decl.params {
            let Some(t) = &p.ty else {
                return Err(self.unsupported("this capability", p.name.span));
            };
            let ty = self.written_type(t)?;
            params.push(self.new_local(ty));
        }
        let inout: Vec<Type> = (Self::inout_params(decl).iter())
            .map(|(i, _)| self.locals[params[*i] as usize])
            .collect();
        let ret = match inout.is_empty() {
            true => ret,
            false => self.inout_tuple(ret, &inout, true),
        };
        let name = self.c.resolution.defs[cap].name.clone();
        let why = kavach_runtime_core::agents::no_own_body_in_test(&name);
        let reason = expr(K::Str(why), self.str_type(), line);
        let fail = K::Fail(Box::new(self.denied(err, reason, line)?));
        let body = Block {
            stmts: vec![Stmt::Expr(expr(fail, Type::Unit, line))],
            value: None,
        };
        Ok(ir::Function {
            name: format!("{name}.{method} in a test"),
            params,
            ret,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line,
            fails: true,
            external: None,
            variadic: false,
        })
    }
}
