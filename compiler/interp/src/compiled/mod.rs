// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Function bodies compiled to closures, once for each body
//! (`docs/architecture/interp-closures.md`). A closure does what the tree
//! walk does for its expression, statement or block, with what never
//! changes worked out when it is made: what a name stands for, the
//! function a call reaches, a literal's value. What isn't compiled yet
//! runs the tree walk, so the code is always complete.

// Code on every nested call's way is written without `?`, as the tree
// walk's is: in a debug build each `?` adds temporaries to the frame
// every nested call adds (spec 3.8).
#![allow(clippy::question_mark)]

mod assigns;
mod calls;
mod exprs;
mod forms;
mod found;
mod methods;
mod operands;
mod patterns;
mod stmts;
mod tries;

use crate::fast_map::FastMap;
use crate::interp::Interp;
use crate::value::Eval;
use kavach_ast::{Block, Expr, FnDecl};
use kavach_resolver::DefId;
use std::cell::RefCell;
use std::rc::Rc;

/// Compiled code: gives what the tree walk gives for its part.
pub(crate) type Code<'a> = Box<dyn Fn(&mut Interp<'a>) -> Eval<'a> + 'a>;

/// Each function's or lambda's body compiled so far, by its address.
pub(crate) type Bodies<'a> = RefCell<FastMap<usize, Rc<Code<'a>>>>;

impl<'a> Interp<'a> {
    /// Runs `b`, the body of `f`: its code, made the first time. A
    /// program running hot has its functions swapped, so it walks them, as
    /// one whose steps are watched does (`Tables::watch`).
    pub(crate) fn run_body(&mut self, f: &'a FnDecl, b: &'a Block) -> Eval<'a> {
        if self.hot.is_some() || self.tables.watching {
            return self.block(b);
        }
        let key = b as *const Block as usize;
        let found = self.tables.bodies.borrow().get(&key).cloned();
        let code = match found {
            Some(code) => code,
            None => {
                self.lets_go_at_its_end(f, b);
                self.compile(key, |i| i.block_code(b))
            }
        };
        code(self)
    }

    /// Runs `body`, a lambda's: its code, made the first time, kept by
    /// its address with the low bit set, which no block's address has.
    pub(crate) fn run_lambda(&mut self, params: &[Option<DefId>], body: &'a Expr) -> Eval<'a> {
        if self.hot.is_some() || self.tables.watching {
            return self.eval(body);
        }
        let key = body as *const Expr as usize | 1;
        let found = self.tables.bodies.borrow().get(&key).cloned();
        let code = match found {
            Some(code) => code,
            None => {
                self.ends_with_change(params, body);
                self.hand_on(params, kavach_checker::lambda_gives(body));
                self.compile(key, |i| {
                    i.lent_sum(body).unwrap_or_else(|| i.expr_code(body))
                })
            }
        };
        code(self)
    }

    #[inline(never)]
    fn compile(&mut self, key: usize, make: impl FnOnce(&Self) -> Code<'a>) -> Rc<Code<'a>> {
        let code = Rc::new(make(self));
        (self.tables.bodies.borrow_mut()).insert(key, Rc::clone(&code));
        code
    }
}

/// The tree walk's code for `e`.
pub(crate) fn walked<'a>(e: &'a Expr) -> Code<'a> {
    Box::new(move |i| i.eval(e))
}

/// Code for `e`, which takes `eval`'s plain path, doing `fast`: as `eval`
/// does, the tree walk while parts of a spawned call are held (spec 9.1),
/// and after it the panic of a value nested too deeply for the stack.
pub(crate) fn plain<'a>(e: &'a Expr, fast: impl Fn(&mut Interp<'a>) -> Eval<'a> + 'a) -> Code<'a> {
    let span = e.span;
    Box::new(move |i| {
        if !i.held.is_empty() {
            return i.eval(e);
        }
        let made = fast(i);
        match i.walked(span) {
            Ok(()) => made,
            Err(stop) => Err(stop),
        }
    })
}

/// `plain` for a leaf, whose plain path walks over no value, so no walk
/// can stop in it: a literal, a variable read.
pub(crate) fn leaf<'a>(e: &'a Expr, fast: impl Fn(&mut Interp<'a>) -> Eval<'a> + 'a) -> Code<'a> {
    Box::new(move |i| match i.held.is_empty() {
        true => fast(i),
        false => i.eval(e),
    })
}

/// `made`, or the panic of a value nested too deeply for the stack that a
/// walk over it noted, as `eval` gives after each expression.
#[inline]
pub(crate) fn walked_after<'a>(i: &Interp<'a>, made: Eval<'a>, span: kavach_ast::Span) -> Eval<'a> {
    match i.walked(span) {
        Ok(()) => made,
        Err(stop) => Err(stop),
    }
}

#[cfg(test)]
mod tests {
    use crate::interp::Interp;

    /// Each function's and lambda's body is compiled on its first call
    /// and kept: running again compiles nothing more, and gives the same.
    #[test]
    fn bodies_are_compiled_once_on_their_first_call() {
        let src = "fn twice(x: Int) -> Int {\n    x * 2\n}\n\nfn main() {\n    let total = 0\n    for i in 0..3 {\n        total += twice(i)\n    }\n    print([1, 2].map(x => x + total))\n}\n";
        let program = kavach_driver::compile(src, "bodies.kav", Default::default());
        assert_eq!(crate::run(&program).stdout, "[7, 8]\n");
        let mut i = Interp::new(&program);
        assert!(i.run_main().is_ok());
        let made = i.tables.bodies.borrow().len();
        // `main`, `twice` and the lambda, at least.
        assert!(made >= 3);
        assert!(i.run_main().is_ok());
        assert_eq!(i.tables.bodies.borrow().len(), made);
    }
}
