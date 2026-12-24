// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The implementations a `test` block gives capabilities, `with Payments
//! = FakePayments()` (spec 11.8), when the test runs as native code
//! (11.2). `kavach test` writes a function for each in the native test
//! program (`tools/cli/src/test_source.rs`), named by [`given_name`],
//! that takes the value and runs the rest of the test. Such a function
//! puts its value on the task's scope stack, as `provide` does (3.12), so
//! the tasks the test spawns have it too. A capability's dispatcher
//! (`lower_dispatch.rs`) calls it when no agent is running.

use crate::lower::{Lowered, Lowerer};
use crate::lower_agents::{Called, Synth, expr, int, not, rt, when};
use kavach_ast::{self as ast, ItemKind};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, FieldShape, FuncId, Shape, Stmt, Type};
use kavach_kir::ir::{Function, VariantShape};
use kavach_resolver::DefId;

/// What the name of a function that gives an implementation starts with,
/// and what comes before the capability's name in it: its bytes in hex, as
/// a function's name has no capital letters (spec 1.5).
const GIVEN: (&str, &str) = ("kavach_native_body_", "_gives_");

/// The name of the function that gives capability `cap`, by its key
/// (`Resolution::cap_key`: `pay.Payments` when `shop` has a `Payments`
/// too), its implementation in native test `i`.
pub fn given_name(i: usize, cap: &str) -> String {
    let hex: String = cap.bytes().map(|b| format!("{b:02x}")).collect();
    format!("{}{i}{}{hex}", GIVEN.0, GIVEN.1)
}

/// The capability function `f` gives an implementation, by key.
fn gives(f: &ast::FnDecl) -> Option<String> {
    let rest = f.name.name.strip_prefix(GIVEN.0)?;
    let (_, hex) = rest.split_once(GIVEN.1)?;
    let byte = |i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    let bytes: Option<Vec<u8>> = (0..hex.len()).step_by(2).map(byte).collect();
    String::from_utf8(bytes?).ok()
}

impl<'a> Lowerer<'a> {
    /// Whether the program is the one `kavach test` builds for tests that
    /// reach C (11.2): its agents keep no state and no journal (8.5).
    pub(crate) fn in_native_test(&self) -> bool {
        self.c.file.items.iter().any(|item| match &item.kind {
            ItemKind::Fn(f) => f.name.name.starts_with(GIVEN.0),
            _ => false,
        })
    }

    /// The union that holds any implementation of `cap`, named `name`.
    pub(crate) fn impl_union(&mut self, name: &str, cap: DefId, span: ast::Span) -> Lowered<Type> {
        let mut variants = Vec::new();
        for d in self.impls(cap) {
            // The capability's own bodies need no value (spec 8.2).
            if d == cap {
                variants.push(VariantShape {
                    name: name.to_string(),
                    fields: Vec::new(),
                    value: None,
                });
                continue;
            }
            let ty = self.adt_instance(d, Vec::new(), span)?;
            variants.push(VariantShape {
                name: self.c.resolution.defs[d].name.clone(),
                fields: vec![FieldShape {
                    name: "it".into(),
                    ty,
                    secret: false,
                    json: Vec::new(),
                }],
                value: None,
            });
        }
        Ok(self.shapes_intern(Shape::Union {
            name: name.to_string(),
            variants,
        }))
    }

    /// Whether a test gives `cap` an implementation.
    pub(crate) fn given_in_a_test(&self, cap: DefId) -> bool {
        let cap_key = self.c.resolution.cap_key(cap);
        self.c.file.items.iter().any(|item| match &item.kind {
            ItemKind::Fn(f) => gives(f).as_ref() == Some(&cap_key),
            _ => false,
        })
    }

    /// `made`, lowered from `f`: when `f` gives an implementation, it
    /// starts by putting it on the scope stack, which the function leaves
    /// however it ends (`lower_scoped::scope_blocks`).
    pub(crate) fn giving(&mut self, f: &ast::FnDecl, mut made: Function) -> Lowered<Function> {
        let Some(cap_key) = gives(f) else {
            return Ok(made);
        };
        let caps = self.agents.caps.iter();
        let cap = (caps.map(|(d, _)| *d)).find(|d| self.c.resolution.cap_key(*d) == cap_key);
        let (Some(cap), Some(&value)) = (cap, made.params.first()) else {
            return Err(self.unsupported("this implementation", f.name.span));
        };
        let (line, span) = (made.line, f.name.span);
        let union = self.impl_union(&cap_key, cap, span)?;
        let ty = made.locals[value as usize];
        let variant = (self.shapes.def_of(ty))
            .and_then(|d| self.impls(cap).iter().position(|x| *x == d))
            .ok_or_else(|| self.unsupported("this implementation", span))?;
        let held = expr(
            K::Record {
                variant: variant as u32,
                fields: vec![expr(K::Local(value), ty, line)],
            },
            union,
            line,
        );
        let counted = int(usize::from(union.is_ref()), line);
        let start = vec![key(cap, line), held, counted];
        let depth = made.locals.len() as ir::Local;
        made.locals.push(Type::I64);
        let start = rt(RtOp::ScopeProvide, start, Type::I64, line);
        made.body.stmts.insert(0, Stmt::Let(depth, start));
        Ok(made)
    }

    /// The implementation the running test gives `cap`, for an agent
    /// whose `start` leaves it out (spec 11.8, decision 0317); when it
    /// gives none, the capability's own bodies.
    pub(crate) fn given_or_own(&mut self, cap: DefId, union: Type, line: u32) -> ir::Expr {
        let some = self.optional_type(union);
        let found = self.new_local(some);
        let get = rt(RtOp::ScopeProvided, vec![key(cap, line)], some, line);
        let present = expr(
            K::IsSome(Box::new(self.local_expr(found, line))),
            Type::Bool,
            line,
        );
        let unwrapped = expr(
            K::Unwrap(Box::new(self.local_expr(found, line))),
            union,
            line,
        );
        let otherwise = match self.has_bodies(cap) {
            true => self.own_impl(cap, union, line),
            false => unwrapped.clone(),
        };
        let block = |value: ir::Expr| Block {
            stmts: Vec::new(),
            value: Some(Box::new(value)),
        };
        let chosen = expr(
            K::If(Box::new(present), block(unwrapped), block(otherwise)),
            union,
            line,
        );
        expr(
            K::Block(Block {
                stmts: vec![Stmt::Let(found, get)],
                value: Some(Box::new(chosen)),
            }),
            union,
            line,
        )
    }

    /// The function that calls `method` on the implementation a test
    /// gives `cap`.
    pub(crate) fn given_id(&mut self, cap: DefId, method: &str) -> FuncId {
        let fid = self.fns.len() as FuncId;
        self.fns.push((None, None));
        let method = method.to_string();
        self.agents.synth.insert(fid, Synth::Given { cap, method });
        fid
    }

    /// `cap.method` on the implementation the running test gives, or
    /// `Denied` when it gives none.
    pub(crate) fn given_fn(&mut self, cap: DefId, method: &str) -> Lowered<Function> {
        let span = self.def_span(cap);
        let name = self.c.resolution.cap_key(cap);
        let decl = self.cap_method(cap, method, span)?;
        let (ret, err) = self.signature(decl)?;
        self.start_function(ret);
        let line = self.line(decl.name.span);
        let mut named = Vec::new();
        for p in &decl.params {
            let ty = match &p.ty {
                Some(t) => self.written_type(t)?,
                None => return Err(self.unsupported("this capability", p.name.span)),
            };
            named.push((p.name.name.clone(), self.new_local(ty)));
        }
        let params: Vec<ir::Local> = named.iter().map(|(_, l)| *l).collect();
        let union = self.impl_union(&name, cap, span)?;
        let some = self.optional_type(union);
        let given = self.new_local(some);
        let found = rt(RtOp::ScopeProvided, vec![key(cap, line)], some, line);
        let present = expr(
            K::IsSome(Box::new(self.local_expr(given, line))),
            Type::Bool,
            line,
        );
        let missing = not(present);
        let denied = self.no_implementation(&name, err, line)?;
        let (value, error) = (self.new_local(ret), self.new_local(err));
        let called = Called::Cap {
            cap,
            method: method.to_string(),
        };
        let inout = self.cap_inout(&called, &named, span)?;
        let slot = expr(
            K::Unwrap(Box::new(self.local_expr(given, line))),
            union,
            line,
        );
        let run = self.impl_chain(slot, cap, method, &named, (value, error), &inout, line)?;
        let fail = expr(
            K::Fail(Box::new(self.local_expr(error, line))),
            Type::Unit,
            line,
        );
        let mut body = Block {
            stmts: vec![
                Stmt::Let(given, found),
                when(missing, vec![denied], line),
                run,
                when(self.failed(error, line), vec![Stmt::Expr(fail)], line),
            ],
            value: (ret != Type::Unit).then(|| Box::new(self.local_expr(value, line))),
        };
        // `inout` values go back with the value (spec 3.9).
        let ret = self.returns_inout(&mut body, &inout, ret, true, line);
        Ok(Function {
            name: format!("a test's {name}.{method}"),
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

/// The key of `cap`'s implementation on the scope stack: below 0, where
/// the checker numbers no provided type (3.12).
fn key(cap: DefId, line: u32) -> ir::Expr {
    expr(K::Int(-2 - cap as i128), Type::I64, line)
}
