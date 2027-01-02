// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The checker's facts the interpreter reads at almost every step, put in
//! fast maps (`fast_map.rs`) once for each program, and each generation
//! of one running hot: what a name stands for, an expression's type, a
//! literal's type, and whether anything at all is noted at an expression.

use crate::fast_map::{FastMap, FastSet};
use kavach_checker::{Prim, Ty};
use kavach_driver::Compiled;
use kavach_resolver::DefId;

pub(crate) struct Tables<'a> {
    /// Each expression something is noted at, by its span: a limit, a
    /// `String<max: n>`, a value made an inline union's member or read
    /// out of one, a constant the checker worked out, a literal that is a
    /// `Json`. `eval` gives every other expression its plain value.
    noted: FastSet<(u32, u32)>,
    /// `kavach audit --panics` (spec 11.10): whether `eval` keeps which
    /// of the watched expressions, all noted, it reached; and those.
    pub(crate) watching: bool,
    reached: std::cell::RefCell<FastSet<(u32, u32)>>,
    /// While watching, each panic of an agent's handler in a scenario:
    /// where, and what it says and the event that led to it.
    pub(crate) crashed: std::cell::RefCell<Vec<(kavach_ast::Span, String, String)>>,
    /// Each call answered without calling anything, by its span: an
    /// embedded file, a `std.reflect` answer, a provided value, a sealed
    /// or made value, a chain run as one loop (`calls.rs`).
    special: FastSet<(u32, u32)>,
    /// What each name stands for, by where it is used.
    pub(crate) uses: FastMap<u32, DefId>,
    /// Each expression's type, by its type key.
    pub(crate) types: FastMap<(u32, u32), &'a Ty>,
    /// The type of each number literal, by where it starts.
    pub(crate) literals: FastMap<u32, Prim>,
    /// Each literal of a generic number type, by where it starts: the
    /// type parameter (spec 2.9).
    pub(crate) param_literals: FastMap<u32, DefId>,
    /// Each call or name given type arguments, by its span.
    given: FastSet<(u32, u32)>,
    /// The names records and variants are made with (`shapes.rs`).
    pub(crate) shapes: crate::shapes::Shapes,
    /// Each float literal's value, read from its text the first time it
    /// runs, by the text's address (`eval.rs`).
    pub(crate) floats: std::cell::RefCell<FastMap<usize, crate::value::Value<'a>>>,
    /// The field each read of a field found last (`names.rs`).
    pub(crate) field_reads: crate::names::FieldReads,
    /// Each function body compiled so far (`compiled/`).
    pub(crate) bodies: crate::compiled::Bodies<'a>,
    /// Each lambda given to `Shared.update`, by its body's address:
    /// whether it ends with one change to the value; and that change, by
    /// its span (`shared_update.rs`).
    pub(crate) lending: std::cell::RefCell<FastMap<usize, bool>>,
    pub(crate) changes: std::cell::RefCell<FastMap<(u32, u32), crate::shared_update::Change>>,
    /// The changes tried before the first of them, by its span.
    pub(crate) tried: std::cell::RefCell<FastMap<(u32, u32), Vec<&'a kavach_ast::Stmt>>>,
    /// The reads that take a name's value, by their start: the only read of
    /// a `match` arm's name, in a `match` whose variable takes the result,
    /// and a parameter's last, where its function ends (`hand_on`).
    pub(crate) last_reads: std::cell::RefCell<std::collections::HashSet<u32>>,
}

impl<'a> Tables<'a> {
    pub(crate) fn of(c: &'a Compiled) -> Self {
        let mut noted = FastSet::default();
        let (n, u) = (&c.numbers, &c.unions);
        noted.extend(n.texts.keys().copied());
        noted.extend(n.widened.iter().copied());
        noted.extend(u.wraps.keys().copied());
        noted.extend(u.unwraps.iter().copied());
        noted.extend(u.type_names.keys().copied());
        noted.extend(u.unknown_wraps.keys().copied());
        noted.extend(u.unknown_finds.keys().copied());
        noted.extend(c.big_constants.keys().copied());
        noted.extend(c.float_constants.keys().copied());
        noted.extend(c.fitted_constants.keys().copied());
        let json = c.resolution.builtin_type("std.json", "Json");
        let types: FastMap<(u32, u32), &'a Ty> =
            c.expr_types.iter().map(|(k, t)| (*k, t)).collect();
        if json.is_some() {
            let is_json = |t: &Ty| matches!(t, Ty::Adt(def, _) if Some(*def) == json);
            noted.extend(types.iter().filter(|(_, t)| is_json(t)).map(|(k, _)| *k));
        }
        let mut special = FastSet::default();
        special.extend(c.embedded.keys().copied());
        special.extend(u.type_ofs.keys().copied());
        special.extend(c.reflect_bools.keys().copied());
        special.extend(c.reflect_texts.keys().copied());
        special.extend(c.provided.keys().copied());
        special.extend(c.sealed_calls.iter().copied());
        special.extend(c.made.has.iter().copied());
        special.extend(c.made.calls.iter().copied());
        special.extend(c.chain_steps.keys().copied());
        Tables {
            noted,
            watching: false,
            reached: Default::default(),
            crashed: Default::default(),
            special,
            uses: c.resolution.uses.iter().map(|(k, d)| (*k, *d)).collect(),
            types,
            literals: c.literal_types.iter().map(|(k, p)| (*k, *p)).collect(),
            param_literals: c.param_literals.iter().map(|(k, d)| (*k, *d)).collect(),
            given: n.given.keys().copied().collect(),
            shapes: Default::default(),
            floats: Default::default(),
            field_reads: crate::names::field_reads(),
            bodies: Default::default(),
            lending: Default::default(),
            changes: Default::default(),
            tried: Default::default(),
            last_reads: Default::default(),
        }
    }

    /// Whether the call at `span` may be answered without calling.
    #[inline]
    pub(crate) fn special(&self, span: kavach_ast::Span) -> bool {
        self.special.contains(&(span.start, span.end))
    }

    /// Whether the call or name at `span` is given type arguments.
    #[inline]
    pub(crate) fn given(&self, span: kavach_ast::Span) -> bool {
        self.given.contains(&(span.start, span.end))
    }

    /// Watches the expressions at `spans` too, before the program runs.
    pub(crate) fn watch(&mut self, spans: impl Iterator<Item = (u32, u32)>) {
        self.noted.extend(spans);
        self.watching = true;
    }

    /// `eval` reached the expression at `at`, while watching.
    #[cold]
    pub(crate) fn reach(&self, at: (u32, u32)) {
        self.reached.borrow_mut().insert(at);
    }

    /// What was reached since the last time this was asked.
    pub(crate) fn take_reached(&self) -> FastSet<(u32, u32)> {
        self.reached.take()
    }

    /// Whether something is noted at the expression at `span`.
    #[inline]
    pub(crate) fn noted(&self, span: kavach_ast::Span) -> bool {
        !self.noted.is_empty() && self.noted.contains(&(span.start, span.end))
    }
}

#[cfg(test)]
mod tests {
    use crate::interp::Interp;

    /// A float literal is read from its text once (`eval.rs`); one of a
    /// generic number type isn't kept, as its type is the running call's.
    #[test]
    fn float_literals_are_read_once_but_generic_ones_each_time() {
        let src = "fn half<T: Floating>(x: T) -> T {\n    x * 0.5\n}\n\nfn quarter() -> Float {\n    0.25\n}\n\nfn main() {\n    print(quarter() + quarter() + quarter())\n    print(half(Float32(3.0)))\n    print(half(3.0))\n}\n";
        let program = kavach_driver::compile(src, "floats.kav", Default::default());
        assert_eq!(crate::run(&program).stdout, "0.75\n1.5\n1.5\n");
        let mut i = Interp::new(&program);
        assert!(i.run_main().is_ok());
        // `0.25` and the two `3.0`s, not `0.5`.
        assert_eq!(i.tables.floats.borrow().len(), 3);
    }
}
