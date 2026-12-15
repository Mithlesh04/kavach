// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The help line under a list or dict literal whose values have different
//! types, when no type is written (spec 2.6): the type that holds them
//! all, made from the program's own types. `["a", 2]` is a `[String |
//! Int]`, and more than three types, or a collection among them, a
//! `[Json]` where every value is data, else an `[Unknown]`.

use crate::checker::Checker;
use crate::common_type::Common;
use crate::ty::Ty;
use crate::unknown::vars_in;
use kavach_ast::*;

impl Checker<'_> {
    /// Notes the name of a `let` or `const` whose value is a list or dict
    /// literal and whose type isn't written, by where the literal's first
    /// entry starts, for `mixed_help`.
    pub(crate) fn name_literal(
        &mut self,
        pattern: &Pattern,
        written: bool,
        value: &Expr,
        mutable: bool,
    ) {
        let first = match &value.kind {
            ExprKind::List(items) | ExprKind::ListOf(items) => items.first(),
            ExprKind::Map(entries) => entries.first().map(|(k, _)| k),
            _ => None,
        };
        self.unions.literal = match (&pattern.kind, first) {
            (PatternKind::Binding(id), Some(first)) if !written => {
                let word = if mutable { "let" } else { "const" };
                Some((first.span.start, format!("{word} {}", id.name)))
            }
            _ => None,
        };
    }

    /// Adds the help line to the error about a literal's first value of
    /// another type, if there is one. `first` is the literal's first
    /// entry, and `whole` the literal's type for that of its values.
    pub(crate) fn mixed_help<'e>(
        &mut self,
        common: &Common,
        first: Option<&Expr>,
        values: impl Iterator<Item = &'e Expr>,
        whole: impl Fn(&str) -> String,
    ) {
        let (Some(told), Some(first)) = (common.told, first) else {
            return;
        };
        let Some((of, all)) = self.mixed_type(&common.found, values) else {
            return;
        };
        let ty = whole(&of);
        let form = match &self.unions.literal {
            Some((at, name)) if *at == first.span.start => format!("`{name}: {ty} = …`"),
            _ => format!("`{ty}`"),
        };
        if let Some(e) = self.errors.get_mut(told) {
            let help = format!("\nhelp: to hold {all}, write the type: {form}");
            e.message.push_str(&help);
        }
    }

    /// The type that holds values of every type in `found`, and "both" or
    /// "them all"; `None` when there is none to advise: the values are all
    /// numbers, where one is nearly always a slip that the message itself
    /// mends, or one has no type of its own yet.
    fn mixed_type<'e>(
        &mut self,
        found: &[Ty],
        values: impl Iterator<Item = &'e Expr>,
    ) -> Option<(String, &'static str)> {
        let (mut types, mut none) = (Vec::new(), false);
        for t in found {
            let t = self.settled(t);
            self.mixed_member(&self.inf.without_numbers(&t), &mut types, &mut none)?;
        }
        let number = |t: &Ty| matches!(t, Ty::Prim(p) if p.is_numeric());
        if types.len() < 2 || types.iter().all(number) {
            return None;
        }
        let all = if types.len() == 2 { "both" } else { "them all" };
        let mut unknown = Vec::new();
        types.iter().for_each(|t| vars_in(t, &mut unknown));
        let open = !unknown.is_empty();
        let simple = |t: &Ty| {
            !matches!(t, Ty::List(_) | Ty::Map(..) | Ty::Set(_) | Ty::Variants(..))
                && !matches!(t, Ty::Anon(_, made) if made.written().is_some())
                && !t.is_unknown()
                && self.inf.params(t).is_empty()
        };
        if types.len() <= 3 && !open && types.iter().all(simple) {
            let union = Ty::Union(types);
            let of = match none {
                true => Ty::Optional(Box::new(union)),
                false => union,
            };
            return Some((self.show(&of), all));
        }
        // A `none` in a `Json` is its `null`.
        if found.iter().zip(values).all(|(t, e)| self.fits_json(t, e)) {
            return Some(("Json".to_string(), all));
        }
        let of = if none { "Unknown?" } else { "Unknown" };
        (!open).then(|| (of.to_string(), all))
    }

    /// Adds the types a value of type `t` may have to `types`, each once,
    /// and to `none` whether it may be missing. `None` for a value that
    /// has an error of its own.
    fn mixed_member(&self, t: &Ty, types: &mut Vec<Ty>, none: &mut bool) -> Option<()> {
        match t {
            Ty::Error | Ty::Unit | Ty::Result(..) => return None,
            Ty::Never => {}
            Ty::Optional(x) => {
                *none = true;
                if !matches!(**x, Ty::Var(_)) {
                    self.mixed_member(x, types, none)?;
                }
            }
            Ty::Union(members) => {
                for m in members {
                    self.mixed_member(m, types, none)?;
                }
            }
            t if types.contains(t) => {}
            t => types.push(t.clone()),
        }
        Some(())
    }

    /// Whether `e`, of type `t`, may go in a `[Json]` (spec 2.12): a
    /// literal of data, or a `Json` already.
    fn fits_json(&self, t: &Ty, e: &Expr) -> bool {
        self.is_json(t)
            || (crate::json_literal_kind(e) && is_data(e)) && {
                let t = self.inf.resolve(t);
                self.not_decodable(&t).is_none()
            }
    }
}

/// Whether `e` can be written as JSON with nothing lost: dicts in it have
/// keys of text, and it holds no `math.nan` and no infinity.
fn is_data(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Infinity => false,
        ExprKind::Field { base, name, .. } => {
            !matches!(&base.kind, ExprKind::Name(m) if m.name == "math")
                || !matches!(name.name.as_str(), "nan" | "inf")
        }
        ExprKind::Unary(_, x) => is_data(x),
        ExprKind::List(xs) | ExprKind::ListOf(xs) | ExprKind::Tuple(xs) => xs.iter().all(is_data),
        ExprKind::Map(entries) => {
            (entries.iter()).all(|(k, v)| matches!(k.kind, ExprKind::Str(_)) && is_data(v))
        }
        _ => true,
    }
}
