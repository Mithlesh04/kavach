// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a program's function: its frame, its arguments given to its
//! parameters, its `require`s and `ensure`s checked (spec 7), and what its
//! `inout` parameters hold kept for the caller (3.9).

use crate::interp::{Frame, Interp};
use crate::value::{Eval, Flow, Value};
use kavach_ast::*;

impl<'a> Interp<'a> {
    /// Calls a function or method. `args` are (name, value) in call order.
    /// `call_fn` (`hot.rs`) calls this, after any swap of functions. It and
    /// `call_in_frame` are on every nested call's way, so their work
    /// before and after the body is in functions of its own, which keeps
    /// each call's frames small (spec 3.8).
    pub(crate) fn call_fn_plain(
        &mut self,
        f: &'a FnDecl,
        self_value: Option<Value<'a>>,
        mut args: Vec<(Option<&str>, Value<'a>)>,
        span: Span,
    ) -> Eval<'a> {
        if let Some(stop) = self.cannot_call(f, span) {
            // As parameters do: the last one first (spec 6.1).
            while args.pop().is_some() {}
            return Err(stop);
        }
        let site = self.hook_site(f, span, &mut args);
        let floor = self.hold_waiting();
        let scopes = self.enter_call(f, self_value, site);
        let result = self.call_in_frame(f, args, span);
        let result = self.leave_call(f, result, scopes, span);
        self.drop_floor = floor;
        result
    }

    /// Why `f` can't be called here, if it can't.
    #[inline(never)]
    fn cannot_call(&mut self, f: &'a FnDecl, span: Span) -> Option<Flow<'a>> {
        if let Err(stop) = self.step(span) {
            return Some(stop);
        }
        // C functions (spec 10.7) run in native code only.
        if let Some(lib) = &f.c_library {
            self.reached_c = true;
            return Some(self.panic(
                format!(
                    "`{}` is a C function (library \"{lib}\"): it runs in native code, so run the program with `kavach run --native` or `kavach build` (spec 10.7)",
                    f.name.name
                ),
                span,
            ));
        }
        if f.c_loaded.is_some() {
            self.reached_c = true;
            return Some(self.panic(
                format!(
                    "`{}` is a function of a C library loaded while running: it runs in native code, so run the program with `kavach run --native` or `kavach build` (spec 10.7)",
                    f.name.name
                ),
                span,
            ));
        }
        crate::stack::too_deep().then(|| {
            self.panic(
                "stack overflow: calls are nested too deeply (spec 3.8)",
                span,
            )
        })
    }

    /// Starts `f`'s frame; gives how many file scopes there were before.
    #[inline(never)]
    pub(crate) fn enter_call(
        &mut self,
        f: &'a FnDecl,
        self_value: Option<Value<'a>>,
        site: Option<i64>,
    ) -> usize {
        let mut generics = self.next_generics.take().unwrap_or_default();
        if let Some(receiver) = &self_value {
            self.receiver_types(f, receiver, &mut generics);
        }
        self.frames.push(Frame {
            vars: crate::fast_map::FastMap::default(),
            self_value,
            its: Vec::new(),
            spawned: Vec::new(),
            returned: None,
            generics,
            site,
        });
        use kavach_runtime_core::fs_scope::{Scope, resolve};
        let before = self.fs_scopes.len();
        if let Some(folder) = f.fs_scope.as_deref() {
            self.fs_scopes.push(Scope::Folder(resolve(folder)));
        }
        if let Some(program) = &f.process_scope {
            self.fs_scopes.push(Scope::Program(program.clone()));
        }
        if let Some(n) = &f.net_scope {
            let (host, port) = (n.host.clone(), n.port);
            self.fs_scopes.push(Scope::Host { host, port });
        }
        before
    }

    /// Ends `f`'s frame, which gave `result`.
    #[inline(never)]
    fn leave_call(
        &mut self,
        f: &'a FnDecl,
        result: Eval<'a>,
        scopes: usize,
        span: Span,
    ) -> Eval<'a> {
        let result = self.join_spawned(result, span);
        // Out of the call, a failure is the call's own error.
        self.leaving = false;
        self.fs_scopes.truncate(scopes);
        // Its parameters end with the call (spec 6.1).
        self.end_frame();
        let result = self.left_call(f, result, span);
        self.drops_at_end(result, span)
    }

    // Without `?`: in a debug build, each `?` adds temporaries to the
    // frame every nested call adds (spec 3.8).
    #[allow(clippy::question_mark)]
    fn call_in_frame(
        &mut self,
        f: &'a FnDecl,
        args: Vec<(Option<&str>, Value<'a>)>,
        span: Span,
    ) -> Eval<'a> {
        if let Err(stop) = self.bind_params(f, args, span) {
            return Err(stop);
        }
        let value = match &f.body {
            Some(body) => match self.block(body) {
                Ok(v) | Err(Flow::Return(v)) => v,
                Err(other) => return Err(other),
            },
            None => Value::Unit,
        };
        self.after_body(f, value)
    }

    /// The arguments `args` of a call of `f`, all of them and in the order
    /// of its parameters: those left out are their defaults.
    pub(crate) fn all_args(
        &mut self,
        f: &'a FnDecl,
        args: crate::calls::Args<'a>,
        span: Span,
    ) -> Result<crate::calls::Args<'a>, Flow<'a>> {
        let scopes = self.enter_call(f, None, None);
        let bound = self.bind_params(f, args, span);
        let mut values = Vec::new();
        for p in &f.params {
            let def = self.decl.get(&p.name.span.start).copied();
            let value = def.and_then(|d| self.frame().vars.remove(&d));
            values.extend(value.map(|v| (None, v)));
        }
        let ended = self.leave_call(f, bound.map(|()| Value::Unit), scopes, span);
        ended.map(|_| values)
    }

    /// Gives `f`'s parameters their values, and checks its `require`s.
    #[inline(never)]
    pub(crate) fn bind_params(
        &mut self,
        f: &'a FnDecl,
        args: Vec<(Option<&str>, Value<'a>)>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let params = f.params.iter().filter(|p| p.name.name != "self");
        if args.iter().all(|(name, _)| name.is_none()) {
            // Only positional arguments, as most calls are: each goes to
            // its parameter in turn, with no lists made.
            let mut args = args.into_iter();
            for p in params {
                let value = args.next().map(|(_, v)| v);
                self.bind_param(p, value, span)?;
            }
        } else {
            let params: Vec<&Param> = params.collect();
            let mut values: Vec<Option<Value<'a>>> = vec![None; params.len()];
            let mut next = 0;
            for (name, value) in args {
                let index = match name {
                    Some(n) => params.iter().position(|p| p.name.name == n),
                    None => {
                        next += 1;
                        Some(next - 1)
                    }
                };
                if let Some(slot) = index.and_then(|i| values.get_mut(i)) {
                    *slot = Some(value);
                }
            }
            for (p, value) in params.into_iter().zip(values) {
                self.bind_param(p, value, span)?;
            }
        }
        for r in &f.requires {
            self.contract("require", r)?;
        }
        Ok(())
    }

    /// Gives parameter `p` the argument `value`, or else its default.
    fn bind_param(
        &mut self,
        p: &'a Param,
        value: Option<Value<'a>>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let value = match (value, &p.default) {
            (Some(v), _) => v,
            (None, Some(d)) => self.eval(d)?,
            (None, None) => {
                return Err(self.panic(format!("missing argument `{}`", p.name.name), span));
            }
        };
        if let Some(&def) = self.decl.get(&p.name.span.start) {
            self.frame().vars.insert(def, value);
        }
        Ok(())
    }

    /// Checks `f`'s `ensure`s on `value`, the call's result, and keeps
    /// what its `inout` parameters hold.
    #[inline(never)]
    fn after_body(&mut self, f: &'a FnDecl, value: Value<'a>) -> Eval<'a> {
        if !f.ensures.is_empty() {
            self.result.push(value.clone());
            let checked = f
                .ensures
                .iter()
                .try_for_each(|e| self.contract("ensure", e).map(|_| ()));
            self.result.pop();
            checked?;
        }
        // What the `inout` parameters hold now goes back (spec 3.9).
        if !f.params.iter().any(|p| p.is_inout) {
            self.inout_out.clear();
            return Ok(value);
        }
        let params = f.params.iter().filter(|p| p.name.name != "self");
        let mut out = Vec::new();
        for (i, p) in params.enumerate().filter(|(_, p)| p.is_inout) {
            let Some(&def) = self.decl.get(&p.name.span.start) else {
                continue;
            };
            if let Some(v) = self.frame().vars.get(&def).cloned() {
                out.push((p.name.name.as_str(), i, v));
            }
        }
        // So does `self`, in an `inout self` method (spec 2.5).
        if f.self_inout()
            && let Some(v) = self.frame().self_value.take()
        {
            out.push(("self", usize::MAX, v));
        }
        self.inout_out = out;
        Ok(value)
    }
}
