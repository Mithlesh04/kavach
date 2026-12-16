// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a number came from, for what a message about it says to write
//! (spec 2.1, decision 0268): a variable whose value lost its fraction in
//! a division of whole numbers, as converting it comes too late, and one
//! whose type a written number settled, as the type is missing where it
//! is declared.

use crate::checker::Checker;
use crate::number_advice::{divided_before, division, short, text, written_number};
use crate::number_mismatch::{Kind, Untyped, kind};
use crate::op_impls::a_shown;
use crate::ty::{Prim, Ty};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// What is known of the numbers variables hold.
#[derive(Default)]
pub(crate) struct Made {
    /// Variables set to a written number with no type: `let total = 0`.
    pub(crate) untyped: HashMap<DefId, Untyped>,
    /// Variables with no type set to nothing yet, or to written numbers in
    /// a list or a dict: `let cart = []`.
    holders: HashMap<DefId, Untyped>,
    /// Variables whose value comes from a division of whole numbers.
    divided: HashMap<DefId, Divided>,
    /// Variables whose whole number is known to come from none.
    undivided: HashSet<DefId>,
    /// The operator beside each number written alone, with its sides, by
    /// where the number starts.
    pub(crate) operands: HashMap<u32, (BinaryOp, Expr, Expr)>,
    /// The variable whose method's arguments are checked next.
    pub(crate) base: Option<Expr>,
}

/// A variable set to a division of whole numbers, and that division.
#[derive(Clone)]
pub(crate) struct Divided {
    pub(crate) name: String,
    pub(crate) value: Expr,
    pub(crate) at: DividedAt,
}

/// Where a variable got the number it divided.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum DividedAt {
    /// The line that declares it, with `const` or `let`.
    Line(&'static str),
    /// Somewhere in what declares it.
    Inside,
    /// A later assignment: `rate /= 100`.
    Assigned,
}

impl Checker<'_> {
    /// What messages need of `name = value`, of type `actual`: whether its
    /// value is a division, whose fraction is lost. And a `Float` one is
    /// no number for a type, nor is `n / 2` the 3 it would be of whole
    /// numbers (spec 2.1, 2.9).
    pub(crate) fn note_number(
        &mut self,
        pattern: &Pattern,
        value: &Expr,
        actual: &Ty,
        mutable: bool,
    ) {
        let word = if mutable { "let" } else { "const" };
        self.note_part(pattern, value, actual, DividedAt::Line(word));
    }

    /// `note_number` for a part of a pattern: `(rate, n) = (off / 100, 1)`.
    fn note_part(&mut self, pattern: &Pattern, value: &Expr, actual: &Ty, at: DividedAt) {
        let id = match (&pattern.kind, &value.kind, self.inf.shallow(actual)) {
            (PatternKind::Binding(id), ..) => id,
            (PatternKind::Tuple(ps), ExprKind::Tuple(vs), Ty::Tuple(ts)) => {
                for ((p, v), t) in ps.iter().zip(vs).zip(&ts) {
                    self.note_part(p, v, t, DividedAt::Inside);
                }
                return;
            }
            _ => return,
        };
        let Some(&def) = self.decl.get(&id.span.start) else {
            return;
        };
        if self.is_float(actual) {
            self.sizes.consts.remove(&def);
        }
        self.note_whole(def, &id.name, value, actual, at);
    }

    /// Notes `x = value` or `x op= value`, of a variable of type `slot`.
    pub(crate) fn note_assigned(&mut self, target: &Expr, op: AssignOp, value: &Expr, slot: &Ty) {
        let ExprKind::Name(id) = &target.kind else {
            return;
        };
        let Some(&def) = self.res.uses.get(&id.span.start) else {
            return;
        };
        let whole = match op.binary() {
            Some(op) => Expr {
                kind: ExprKind::Binary(op, Box::new(target.clone()), Box::new(value.clone())),
                span: value.span,
            },
            None => value.clone(),
        };
        self.note_whole(def, &id.name, &whole, slot, DividedAt::Assigned);
    }

    fn note_whole(&mut self, def: DefId, name: &str, value: &Expr, t: &Ty, at: DividedAt) {
        if self.number_type(t).map(kind) != Some(Kind::Whole) {
            return;
        }
        // `const pct = share * 2`: its fraction was lost where `share`'s was.
        let from = match division(value) {
            Some(_) => Some(Divided {
                name: name.to_string(),
                value: value.clone(),
                at,
            }),
            None => self.divided_origin(value).cloned(),
        };
        if let Some(from) = from {
            self.sizes.made.divided.insert(def, from);
        }
        match self.undivided(value) {
            true => self.sizes.made.undivided.insert(def),
            false => self.sizes.made.undivided.remove(&def),
        };
    }

    /// Whether the whole number `x` is known to come from no division:
    /// written numbers, and arithmetic on such variables.
    pub(crate) fn undivided(&self, x: &Expr) -> bool {
        match &x.kind {
            ExprKind::Int(_) | ExprKind::BigInt(_) => true,
            ExprKind::Name(id) => {
                let def = self.res.uses.get(&id.span.start);
                def.is_some_and(|d| self.sizes.made.undivided.contains(d))
            }
            ExprKind::Unary(_, x) => self.undivided(x),
            ExprKind::Binary(BinaryOp::Div, ..) => false,
            ExprKind::Binary(_, l, r) => self.undivided(l) && self.undivided(r),
            _ => false,
        }
    }

    /// The advice when a name in `x` was set to a division of whole
    /// numbers: its fraction was lost there, and a conversion here comes
    /// too late.
    pub(crate) fn divided_name(&self, x: &Expr, to: &str) -> Option<String> {
        let (name, from) = self.division_of(x)?;
        Some(divided_before(name, from, to))
    }

    /// The division the first name in `x` that comes from one does.
    pub(crate) fn divided_origin(&self, x: &Expr) -> Option<&Divided> {
        self.division_of(x).map(|(_, from)| from)
    }

    fn division_of<'e>(&self, x: &'e Expr) -> Option<(&'e str, &Divided)> {
        match &x.kind {
            ExprKind::Name(id) => {
                let def = self.res.uses.get(&id.span.start)?;
                Some((&id.name, self.sizes.made.divided.get(def)?))
            }
            ExprKind::Unary(UnaryOp::Neg, x) => self.division_of(x),
            ExprKind::Binary(_, l, r) => (self.division_of(l)).or_else(|| self.division_of(r)),
            _ => None,
        }
    }
}

impl Checker<'_> {
    /// Notes `let name = 0`, whose type is its number's own (spec 1.7), or
    /// `let name = []`, whose type the first number put in it settles.
    pub(crate) fn note_untyped(&mut self, pattern: &Pattern, value: &Expr, mutable: bool) {
        let PatternKind::Binding(id) = &pattern.kind else {
            return;
        };
        let Some(&def) = self.decl.get(&id.span.start) else {
            return;
        };
        let untyped = Untyped {
            word: if mutable { "let" } else { "const" },
            number: value.clone(),
        };
        if written_number(value).is_some() {
            self.sizes.made.untyped.insert(def, untyped);
        } else if holder(value).is_some() {
            self.sizes.made.holders.insert(def, untyped);
        }
    }

    /// The message when `e`, a `got`, goes in `target`: a variable, or an
    /// item of one, that a written whole number made hold `want`s.
    /// Rounding `e` would change the amount, so the type to write is where
    /// the variable is declared (spec 1.7).
    pub(crate) fn untyped_holder(
        &self,
        target: &Expr,
        e: &Expr,
        want: &Ty,
        got: &Ty,
    ) -> Option<String> {
        let mut target = target;
        while let ExprKind::Index { base, .. } = &target.kind {
            target = base;
        }
        let ExprKind::Name(id) = &target.kind else {
            return None;
        };
        let def = self.res.uses.get(&id.span.start)?;
        let made = self.sizes.made.holders.get(def)?;
        let (w, g) = (self.number_type(&bare(want))?, self.number_type(got)?);
        if kind(w) != Kind::Whole || kind(g) == Kind::Whole {
            return None;
        }
        let held = self.defaulted(self.locals.get(def)?);
        let (word, name, value) = (made.word, &id.name, holder(&made.number)?);
        let line = |p: Prim| {
            let t = holding(&held, w, p)?;
            Some(format!("`{word} {name}: {} = {value}`", self.show(&t)))
        };
        let found = format!(
            "`{}` is {}, and `{word} {name} = {value}` has no type, so a whole number settled what it holds. Write the type there",
            text(e),
            a_shown(g.name())
        );
        Some(
            match kind(g) == Kind::Float && written_number(e).is_some() {
                true => format!(
                    "{found}: {} for money and other exact amounts, or {} where the nearest float will do (spec 1.7)",
                    line(Prim::Decimal)?,
                    line(g)?
                ),
                false => format!("{found}: {} (spec 1.7)", line(g)?),
            },
        )
    }
}

fn bare(t: &Ty) -> Ty {
    match t {
        Ty::Optional(t) => (**t).clone(),
        t => t.clone(),
    }
}

/// `t` with `to` for the `from` its values are: a dict's keys stay.
fn holding(t: &Ty, from: Prim, to: Prim) -> Option<Ty> {
    let inside = |t: &Ty| holding(t, from, to).map(Box::new);
    Some(match t {
        Ty::Prim(p) if *p == from => Ty::Prim(to),
        Ty::List(t) => Ty::List(inside(t)?),
        Ty::Optional(t) => Ty::Optional(inside(t)?),
        Ty::Map(k, v) => Ty::Map(k.clone(), inside(v)?),
        _ => return None,
    })
}

/// `e` as code when it holds nothing but written numbers and text: `[]`,
/// `{"food": 0}`, `none`.
fn holder(e: &Expr) -> Option<String> {
    let part = |x: &Expr| match &x.kind {
        ExprKind::Str(_) => short(x),
        _ => written_number(x).or_else(|| holder(x)),
    };
    Some(match &e.kind {
        ExprKind::None => "none".to_string(),
        ExprKind::List(xs) => {
            let parts: Option<Vec<_>> = xs.iter().map(part).collect();
            format!("[{}]", parts?.join(", "))
        }
        ExprKind::Map(xs) if xs.is_empty() => "{:}".to_string(),
        ExprKind::Map(xs) => {
            let one = |(k, v): &(Expr, Expr)| Some(format!("{}: {}", part(k)?, part(v)?));
            let parts: Option<Vec<_>> = xs.iter().map(one).collect();
            format!("{{{}}}", parts?.join(", "))
        }
        _ => return None,
    })
}
