// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `--fn` and `--test` (spec 10.9): one function run instead of `main`, and
//! which function or `test` block a name names, in the whole program or in
//! the module of the file given (11.9).

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::ItemKind;

impl<'a> Interp<'a> {
    /// The program's own function or method named `name` (`Type.method`),
    /// for `--fn` (spec 10.9): of `module` only, when one is given.
    fn own_fn(&self, name: &str, module: Option<usize>) -> Option<&'a kavach_ast::FnDecl> {
        (self.c.own_items().iter())
            .filter(|item| self.is_of(module, item.span.start))
            .flat_map(|item| self.fns_of(item))
            .find(|(n, _)| n == name)
            .map(|(_, f)| f)
    }

    /// Whether the source at `at` is in `module`, or none is given.
    pub(crate) fn is_of(&self, module: Option<usize>, at: u32) -> bool {
        module.is_none_or(|m| self.c.resolution.module_at(at) == m)
    }

    /// `--fn` or `--test` naming nothing the program declares (spec 10.9).
    pub(crate) fn missing(&self, opts: &crate::TestOptions) -> Option<String> {
        if let Some(name) = opts.only.as_deref() {
            let why = format!("kavach test --fn: the program declares no function `{name}`");
            return self.own_fn(name, opts.module).is_none().then_some(why);
        }
        let name = opts.block.as_deref()?;
        let named = |item: &kavach_ast::Item| match &item.kind {
            ItemKind::Test(t) => {
                self.is_of(opts.module, item.span.start)
                    && block_name(self.text(t.name.span)) == name
            }
            _ => false,
        };
        let why = format!("kavach test --test: the program has no `test` block \"{name}\"");
        (!self.c.own_items().iter().any(named)).then_some(why)
    }

    /// `kavach run file --fn name` (spec 10.9): runs the function `name`,
    /// which takes no arguments, instead of `main`, and prints what it
    /// gave unless it gave `()`.
    pub(crate) fn run_fn(&mut self, name: &str, module: Option<usize>) -> Result<(), Flow<'a>> {
        let refuse = |i: &mut Self, why: String| {
            i.err.push_str(&format!("error: kavach run --fn: {why}\n"));
            Err(Flow::Exit(1))
        };
        let Some(f) = self.own_fn(name, module).filter(|_| !name.contains('.')) else {
            return refuse(self, format!("the program declares no function `{name}`"));
        };
        if !f.params.is_empty() {
            let why = format!("{name} takes arguments; it runs a function that takes none");
            return refuse(self, why);
        }
        self.module_consts_first()?;
        match self.call_fn(f, None, Vec::new(), f.name.span)? {
            Value::Unit => {}
            v => {
                let shown = self.shown_value(f, &v);
                self.out.push_str(&format!("{shown}\n"));
            }
        }
        Ok(())
    }
}

/// `kavach run file --fn name` (spec 10.9): runs the function `name`
/// instead of `main`, as [`crate::run_live_with_args`] runs `main`:
/// the one of `module`, when one is given.
pub fn run_fn_live(
    program: &kavach_driver::Compiled,
    name: &str,
    module: Option<usize>,
) -> crate::Output {
    crate::on_big_stack(program, true, Default::default(), |i| {
        i.entry = Some((name.to_string(), module));
        crate::main_of(i, &[], false)
    })
}

/// A `test` block's name as `--test` gives it: its text without quotes.
pub(crate) fn block_name(written: &str) -> &str {
    written.trim_matches(['"', '`'])
}
