// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! List, dict, tuple and anonymous record literals (spec 2.2, 2.3,
//! 2.14). Where the literal's type is expected, each part is checked
//! against its own type with `fits`, so a function in it keeps to a
//! `uses` limit and a `T` fills a `T?` (split from `exprs.rs`).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// The `T` a collection literal `e` fills where a `T?` is expected
    /// (spec 2.7): its items and its limit are checked against it.
    pub(crate) fn literal_in_optional(&self, e: &Expr, expected: &Ty) -> Option<Ty> {
        let literal = match &e.kind {
            ExprKind::List(_) | ExprKind::Map(_) => true,
            ExprKind::Call { callee, .. } => {
                self.is_set_of(callee)
                    || matches!(&callee.kind, ExprKind::Name(n) if n.name == "Ring")
            }
            _ => false,
        };
        match self.inf.shallow_keep(expected) {
            Ty::Optional(t) if literal => Some(*t),
            _ => None,
        }
    }

    pub(crate) fn list_literal(&mut self, items: &[Expr], expected: Option<&Ty>) -> Ty {
        let item = match expected.map(|t| self.inf.shallow(t)) {
            Some(Ty::List(t)) => Some(*t),
            // A list given where a `Stream<T>` is expected is one (2.22).
            Some(Ty::Builtin("Stream", args)) if args.len() == 1 => Some(args[0].clone()),
            _ => None,
        };
        let mut common = self.common_type(item, items.iter());
        // Only the first item that doesn't fit is reported: the others
        // are most often the same mistake (`first<String>([1, 2])`).
        let mut reported = false;
        for x in items {
            let Err(actual) = self.check_common(&mut common, x) else {
                continue;
            };
            if !self.tell_common(&mut common) || std::mem::replace(&mut reported, true) {
                continue;
            }
            let item = &common.want;
            // `[2, 3, [4, 5]]`: a list holds one type.
            let lists = |t: &Ty| matches!(t, Ty::List(_));
            let (want, got) = (self.inf.resolve(item), self.inf.resolve(&actual));
            if lists(&want) != lists(&got) {
                let (want, got) = (self.show(&want), self.show(&got));
                self.error(
                    x.span,
                    Code::TypeMismatch, format!("expected `{want}`, found `{got}`: a list holds one type; to mix numbers and lists, use a union (2.6) or `Json` (2.12)"),
                );
            } else {
                self.mismatch(x, item, &actual);
            }
        }
        self.mixed_help(&common, items.first(), items.iter(), |t| format!("[{t}]"));
        Ty::List(Box::new(self.common_of(common)))
    }

    pub(crate) fn dict_literal(&mut self, entries: &[(Expr, Expr)], expected: Option<&Ty>) -> Ty {
        // `tasks.push({title: "Bake"})`: a record is made with its type.
        if let Some(t) = expected
            && let Ty::Adt(def, _) = self.inf.shallow(t)
            && matches!(
                self.types.get(&def).map(|t| &t.shape),
                Some(crate::checker::Shape::Record(_))
            )
            && let Some(record) = crate::what_to_write::as_record(entries)
            && let (Some((first, _)), Some((_, last))) = (entries.first(), entries.last())
        {
            let name = self.def_name(def).to_string();
            let span = kavach_ast::Span {
                start: first.span.start,
                end: last.span.end,
            };
            self.error(
                span,
                Code::TypeMismatch,
                format!(
                    "`{{…}}` is a dict, and here a `{name}` goes: write `{name}{record}` (spec 2.4)"
                ),
            );
            return Ty::Error;
        }
        // Where a dict is expected, each entry is checked against
        // its key and value types, as a list's items are.
        let (k, v) = match expected.map(|t| self.inf.shallow(t)) {
            Some(Ty::Map(k, v)) => (*k, Some(*v)),
            _ => (self.fresh(), None),
        };
        let mut common = self.common_type(v, entries.iter().map(|(_, v)| v));
        for (key, value) in entries {
            self.check_expect(key, &k);
            let before = self.errors.len();
            if let Err(actual) = self.check_common(&mut common, value)
                && self.tell_common(&mut common)
            {
                let told = self.errors.len();
                self.mismatch(value, &common.want, &actual);
                // Functions of different types have a message of their own.
                if !matches!(self.inf.resolve(&common.want), Ty::Fn(..)) {
                    self.record_help(told, entries);
                }
            }
            self.dict_of_functions_hint(before, value.span);
        }
        let key = self.show(&k);
        let (first, values) = (
            entries.first().map(|(k, _)| k),
            entries.iter().map(|(_, v)| v),
        );
        self.mixed_help(&common, first, values, |t| format!("{{{key}: {t}}}"));
        Ty::Map(Box::new(k), Box::new(self.common_of(common)))
    }

    pub(crate) fn tuple_literal(&mut self, items: &[Expr], expected: Option<&Ty>) -> Ty {
        // `()` where a `partial` type is wanted: its value with every
        // field left out (spec 2.24).
        if items.is_empty() && expected.is_some_and(|t| self.clearable_in(t).is_some()) {
            return self.record_literal(&[], expected);
        }
        // Where a tuple of as many parts is expected, each part is
        // checked against its type, as a record literal's fields are.
        let want = match expected.map(|t| self.inf.shallow(t)) {
            Some(Ty::Tuple(ts)) if ts.len() == items.len() => ts,
            _ => Vec::new(),
        };
        let mut parts = Vec::new();
        for (i, x) in items.iter().enumerate() {
            parts.push(match want.get(i) {
                Some(t) => {
                    let given = self.check_expect(x, t);
                    self.numbered(t, given)
                }
                None => self.part(x),
            });
        }
        Ty::Tuple(parts)
    }

    pub(crate) fn record_literal(&mut self, fields: &[(Ident, Expr)], expected: Option<&Ty>) -> Ty {
        // Where a record of known fields is expected, each field is
        // checked against its type, so a `T` fills a `T?` (2.7).
        let (wanted, made) = match expected.map(|t| self.inf.resolve(t)) {
            Some(Ty::Anon(fs, made)) => (fs, made),
            _ => (Vec::new(), Default::default()),
        };
        let mut fs: Vec<(String, Ty)> = Vec::new();
        for (name, x) in fields {
            let ty = match wanted.iter().find(|(n, _)| *n == name.name) {
                // On a `partial` type, `R`'s field type (spec 2.24).
                Some((_, want)) => {
                    let given = self.partial_want(&made, &name.name, want);
                    let given = self.check_expect(x, &given);
                    self.numbered(want, given)
                }
                None => self.part(x),
            };
            if fs.iter().any(|(n, _)| *n == name.name) {
                self.error(
                    name.span,
                    Code::Duplicate,
                    format!("the field `{}` is written twice", name.name),
                );
                continue;
            }
            fs.push((name.name.clone(), ty));
        }
        // A field with a default value, in a type made from a record, may
        // be left out (spec 2.24): running code fills it in.
        for (name, want) in &wanted {
            if made.has_default(name) && !fs.iter().any(|(n, _)| n == name) {
                fs.push((name.clone(), want.clone()));
            }
        }
        if let Some((first, _)) = fields.first() {
            let order = fs.iter().map(|(n, _)| n.clone()).collect();
            self.made.facts.note_order(first.span.start, order);
        }
        fs.sort_by(|a, b| a.0.cmp(&b.0));
        // Its fields' marks (`secret`, defaults) when it is that shape.
        let same = fs.len() == wanted.len() && fs.iter().zip(&wanted).all(|(a, b)| a.0 == b.0);
        Ty::Anon(fs, if same { made } else { Default::default() })
    }

    /// A part of a tuple or a record with no type written for it.
    fn part(&mut self, x: &Expr) -> Ty {
        let t = self.value(x, None);
        self.some_value(x, t, "use")
    }

    /// Whether `callee` is the built-in `Set.of`.
    pub(crate) fn is_set_of(&self, callee: &Expr) -> bool {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        name.name == "of"
            && matches!(&base.kind, ExprKind::Name(s) if s.name == "Set"
                && self.res.def_at(s.span.start).is_none_or(|d| d.kind == DefKind::Builtin))
    }

    /// `Set.of(a, b, …)`: where a set is expected, each value is checked
    /// against its item type, as a list's items are (spec 2.2).
    pub(crate) fn set_of(
        &mut self,
        generics: &[TypeExpr],
        args: &[Arg],
        expected: Option<&Ty>,
    ) -> Ty {
        let item = match expected.map(|t| self.inf.shallow(t)) {
            Some(Ty::Set(t)) if generics.is_empty() => *t,
            _ => self.written_type(generics, 0),
        };
        for a in args {
            self.check_expect(&a.value, &item);
        }
        Ty::Set(Box::new(item))
    }

    /// `List.capacity(n)`, `Dict.capacity(n)`, `Set.capacity(n)`, at most
    /// `n` entries, maybe with the first ones (spec 2.2). With none, the
    /// types are those written, or come from where the value goes, as
    /// `{:}`.
    pub(crate) fn with_capacity(
        &mut self,
        type_name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Ty {
        self.check_known_capacity(type_name, args);
        let (made, first) = match type_name {
            "Dict" => {
                let (k, v) = (
                    self.written_type(generics, 0),
                    self.written_type(generics, 1),
                );
                let (k, v) = (Box::new(k), Box::new(v));
                (Ty::Map(k.clone(), v.clone()), Ty::Map(k, v))
            }
            "Set" => {
                let t = Box::new(self.written_type(generics, 0));
                (Ty::Set(t.clone()), Ty::List(t))
            }
            "Ring" => {
                let t = self.written_type(generics, 0);
                (Ty::Builtin("Ring", vec![t.clone()]), Ty::List(Box::new(t)))
            }
            _ => {
                let t = Box::new(self.written_type(generics, 0));
                (Ty::List(t.clone()), Ty::List(t))
            }
        };
        let params = [
            ("n".to_string(), Ty::Prim(Prim::Int), false),
            ("first".to_string(), first, true),
        ];
        self.args(args, &params, span, "`capacity`", "argument");
        made
    }
}
