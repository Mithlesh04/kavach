// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a `match`'s arms cover between them (spec 4.3), looking inside
//! tuples, records and variants. The arms are rows of patterns, one
//! column for the value matched. A column is split by the cases its type
//! has (a union's variants, `true` and `false`, `none` and a present
//! value, a tuple's or record's one shape): each case keeps the rows that
//! may match it, with a column for each part inside, until no column is
//! left. A case no row is left for is missed (Maranget's way, "Warnings
//! for pattern matching"). What is missed is in `missed.rs`.

use crate::checker::{Checker, FieldInfo, Shape};
use crate::missed::{Missed, OTHER, texts};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::cell::Cell;
use std::collections::HashMap;

/// One arm's patterns, one for each column left: `None` matches every
/// value.
type Row<'p> = Vec<Option<&'p Pattern>>;

/// The steps one `match` may take: far more than any real one needs. Past
/// it, the `match` is asked for a `_` arm.
const STEPS: u32 = 200_000;

/// The most cases named that differ only inside one case.
const NAMED: usize = 8;

/// One case of a column's type.
struct Case {
    key: Key,
    /// The names of a variant's or record's fields.
    names: Vec<String>,
    /// The types of the parts inside, each a column of its own.
    parts: Vec<Ty>,
    /// The case missed, given what is missed of its parts.
    missed: Box<dyn Fn(Vec<Missed>) -> Missed>,
}

/// Which case a pattern is for.
#[derive(PartialEq, Eq, Hash, Clone)]
enum Key {
    /// A type with one shape: a tuple, a record.
    Only,
    Variant(DefId),
    Bool(bool),
    None,
    Present,
    Ok,
    Err,
    Member(usize),
}

impl Checker<'_> {
    /// A `match` must cover every possible case (spec 4.3).
    pub(crate) fn check_coverage(&mut self, arms: &[MatchArm], ty: &Ty, span: Span) {
        let open: Vec<&Pattern> = (arms.iter().filter(|a| a.guard.is_none()))
            .flat_map(|a| a.pattern.alternatives())
            .collect();
        let missed = self.missed(&open, ty);
        if missed.is_empty() {
            return;
        }
        if matches!(self.inf.resolve(ty), Ty::Builtin("Error", _)) {
            self.error(
                span,
                Code::NotCovered,
                "a `match` on an `Error` needs a `_ => …` arm: an `Error` can hold any error type",
            );
            return;
        }
        if self.inf.shallow(ty).is_unknown() {
            self.error(
                span,
                Code::NotCovered,
                "a `match` on an `Unknown` needs a `_ => …` arm: it may hold any type (spec 2.23)",
            );
            return;
        }
        let missing = texts(&missed);
        let list = (missing.iter())
            .map(|m| match m.as_str() {
                OTHER => m.clone(),
                _ => format!("`{m}`"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let add = match missing.iter().any(|m| m == OTHER) {
            true => ": add `_ => …`",
            false => "",
        };
        // A refusal nobody wrote in the union (spec 8.2).
        let mut of = self.inf.resolve(ty);
        if let Ty::Result(_, e) = of {
            of = *e;
        }
        let why = match of {
            Ty::Adt(d, _) if list.contains("Denied") => self.res.refusal_note(d),
            _ => String::new(),
        };
        // An arm with a type as its pattern is told already.
        let arm = |e: &crate::Diagnostic| {
            e.message.contains("` is a type")
                && span.start <= e.span.start
                && e.span.end <= span.end
        };
        if self.errors.iter().any(arm) {
            return;
        }
        self.error(
            span,
            Code::NotCovered,
            format!("this `match` does not cover {list}{add}{why}"),
        );
    }

    /// The cases of `ty` that no pattern of `pats` matches.
    pub(crate) fn missed(&self, pats: &[&Pattern], ty: &Ty) -> Vec<Missed> {
        let rows: Vec<Row> = pats.iter().map(|p| vec![self.cell(p, ty)]).collect();
        let steps = Cell::new(0);
        (self.uncovered(&rows, std::slice::from_ref(ty), true, &steps))
            .into_iter()
            .flatten()
            .collect()
    }

    /// The values `rows` miss between them, as what is missed of each
    /// column; `top` for the column of the `match` itself, whose cases
    /// are all named.
    fn uncovered(
        &self,
        rows: &[Row],
        types: &[Ty],
        top: bool,
        steps: &Cell<u32>,
    ) -> Vec<Vec<Missed>> {
        let Some((ty, rest)) = types.split_first() else {
            return if rows.is_empty() {
                vec![vec![]]
            } else {
                vec![]
            };
        };
        steps.set(steps.get() + 1);
        if steps.get() > STEPS {
            return vec![vec![Missed::Other; types.len()]];
        }
        // A type an earlier error left unknown.
        if matches!(self.inf.shallow(ty), Ty::Error) || self.inf.is_open(ty) {
            return Vec::new();
        }
        if !top && rows.iter().all(|r| r[0].is_none()) {
            let rows: Vec<Row> = rows.iter().map(|r| r[1..].to_vec()).collect();
            return before(Missed::Any, self.uncovered(&rows, rest, false, steps));
        }
        let cases = self.cases(ty);
        // The rows for each case, and those for every case.
        let mut by_case: HashMap<Key, Vec<&Row>> = HashMap::new();
        let mut every: Vec<&Row> = Vec::new();
        for row in rows {
            match row[0] {
                None => every.push(row),
                Some(p) => {
                    for key in self.keys(p, ty) {
                        by_case.entry(key).or_default().push(row);
                    }
                }
            }
        }
        // A type with too many values to list them: only a name takes them.
        let Some(cases) = cases else {
            let rows: Vec<Row> = every.iter().map(|r| r[1..].to_vec()).collect();
            return before(Missed::Other, self.uncovered(&rows, rest, false, steps));
        };
        let mut out = Vec::new();
        for case in cases {
            let own = by_case.get(&case.key).map_or(&[][..], |r| &r[..]);
            let mut inside: Vec<Row> = Vec::with_capacity(own.len() + every.len());
            for row in own {
                let p = row[0].expect("a row of one case has its pattern");
                let mut cells = self.parts(p, &case);
                cells.extend(&row[1..]);
                inside.push(cells);
            }
            for row in &every {
                let mut cells = vec![None; case.parts.len()];
                cells.extend(&row[1..]);
                inside.push(cells);
            }
            let n = case.parts.len();
            let mut types = case.parts.clone();
            types.extend_from_slice(rest);
            for mut missed in self.uncovered(&inside, &types, false, steps) {
                let rest = missed.split_off(n);
                let mut one = vec![(case.missed)(missed)];
                one.extend(rest);
                out.push(one);
                if !top && out.len() >= NAMED {
                    return out;
                }
            }
        }
        out
    }

    /// The cases of type `ty`, or `None` when they can't be listed.
    fn cases(&self, ty: &Ty) -> Option<Vec<Case>> {
        let case = |key, parts, missed: Box<dyn Fn(Vec<Missed>) -> Missed>| Case {
            key,
            names: Vec::new(),
            parts,
            missed,
        };
        let inside = |key, t: Ty, of: fn(Box<Missed>) -> Missed| {
            let missed = move |mut m: Vec<Missed>| of(Box::new(m.pop().unwrap_or(Missed::Any)));
            case(key, vec![t], Box::new(missed))
        };
        let word = |key, text: String| {
            case(
                key,
                Vec::new(),
                Box::new(move |_| Missed::Word(text.clone())),
            )
        };
        Some(match self.inf.resolve(ty) {
            Ty::Prim(Prim::Bool) => [true, false]
                .map(|b| word(Key::Bool(b), b.to_string()))
                .into(),
            // The present values, by the patterns for what is inside (C9).
            Ty::Optional(inner) => vec![
                word(Key::None, "none".to_string()),
                inside(Key::Present, *inner, Missed::Present),
            ],
            Ty::Result(ok, err) => vec![
                inside(Key::Ok, *ok, |_| Missed::Word("ok(…)".to_string())),
                inside(Key::Err, self.kept_err(ty).unwrap_or(*err), Missed::Err),
            ],
            Ty::Tuple(parts) => vec![case(Key::Only, parts, Box::new(Missed::Tuple))],
            // Each member, by an arm `s: String` (spec 2.6).
            Ty::Union(members) => (members.iter().enumerate())
                .map(|(i, m)| word(Key::Member(i), self.show(m)))
                .collect(),
            Ty::Adt(def, args) => {
                let subst = self.subst_of(def, &args);
                let of_fields = |key, name: String, fs: &[FieldInfo], record: bool| {
                    let parts = fs.iter().map(|f| self.inf.subst(&f.ty, &subst)).collect();
                    let names: Vec<String> = fs.iter().map(|f| f.name.clone()).collect();
                    let fields = names.clone();
                    let missed = move |m: Vec<Missed>| Missed::Fields {
                        name: name.clone(),
                        parts: fields.iter().cloned().zip(m).collect(),
                        record,
                    };
                    Case {
                        key,
                        names,
                        parts,
                        missed: Box::new(missed),
                    }
                };
                match &self.types.get(&def)?.shape {
                    // Named as a case is written: with the union (decision
                    // 0070). A form of a union has only the variants it
                    // keeps (spec 2.24).
                    Shape::Union(vs) => {
                        let kept = self.kept(ty);
                        (vs.iter())
                            .filter(|v| kept.as_ref().is_none_or(|k| k.contains(&v.name)))
                            .map(|v| {
                                let name = format!("{}.{}", self.def_name(def), v.name);
                                of_fields(Key::Variant(v.def), name, &v.fields, false)
                            })
                            .collect()
                    }
                    Shape::Record(fs) => {
                        let name = self.def_name(def).to_string();
                        vec![of_fields(Key::Only, name, fs, true)]
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    /// The cases of type `ty` that pattern `p` is for; none when it
    /// matches only some values of a type whose cases can't be listed.
    fn keys(&self, p: &Pattern, ty: &Ty) -> Vec<Key> {
        let ty = self.inf.resolve(ty);
        match (&p.kind, &ty) {
            (PatternKind::None, Ty::Optional(_)) => vec![Key::None],
            (_, Ty::Optional(_)) => vec![Key::Present],
            (PatternKind::Ok(_), Ty::Result(..)) => vec![Key::Ok],
            (PatternKind::Err(_), Ty::Result(..)) => vec![Key::Err],
            (PatternKind::Tuple(items), Ty::Tuple(ts)) if items.len() == ts.len() => {
                vec![Key::Only]
            }
            (PatternKind::Literal(e), Ty::Prim(Prim::Bool)) => match &e.kind {
                ExprKind::Bool(b) => vec![Key::Bool(*b)],
                _ => Vec::new(),
            },
            (PatternKind::Typed(..), Ty::Union(members)) => {
                let taken = self.unions.patterns.get(&p.span.start);
                (members.iter().enumerate())
                    .filter(|(_, m)| match taken {
                        Some(Ty::Union(taken)) => taken.contains(m),
                        taken => taken == Some(m),
                    })
                    .map(|(i, _)| Key::Member(i))
                    .collect()
            }
            (PatternKind::Variant { path, .. }, Ty::Adt(of, _)) => {
                let last = path.segments.last();
                match last.and_then(|l| self.pattern_variants.get(&l.span.start)) {
                    Some(def) if def == of => vec![Key::Only],
                    Some(def) => vec![Key::Variant(*def)],
                    None => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    /// The patterns `p`, which is for `case`, has for its parts.
    fn parts<'p>(&self, p: &'p Pattern, case: &Case) -> Row<'p> {
        let one = |x: &'p Pattern| vec![self.cell(x, &case.parts[0])];
        match (&p.kind, &case.key) {
            (_, Key::Present) => one(p),
            (PatternKind::Ok(x) | PatternKind::Err(x), _) => one(x),
            (PatternKind::Tuple(items), _) => (items.iter().zip(&case.parts))
                .map(|(x, t)| self.cell(x, t))
                .collect(),
            (PatternKind::Variant { fields, .. }, _) => {
                let mut row = vec![None; case.parts.len()];
                for (k, f) in fields.iter().flatten().enumerate() {
                    // The field it names, or the one at its place.
                    let at = match &f.name {
                        Some(n) => case.names.iter().position(|name| *name == n.name),
                        None => Some(k),
                    };
                    if let Some(at) = at.filter(|at| *at < row.len()) {
                        row[at] = self.cell(&f.pattern, &case.parts[at]);
                    }
                }
                row
            }
            _ => Vec::new(),
        }
    }

    /// `p` as a column's pattern for a value of type `ty`: `None` when it
    /// is a name or `_`, or one an error already refused.
    fn cell<'p>(&self, p: &'p Pattern, ty: &Ty) -> Option<&'p Pattern> {
        let every = match &p.kind {
            PatternKind::Wildcard | PatternKind::Binding(_) => true,
            PatternKind::List { .. } | PatternKind::Record(_) => true,
            PatternKind::Tuple(items) => {
                !matches!(self.inf.shallow(ty), Ty::Tuple(_) | Ty::Optional(_))
                    && (items.iter())
                        .all(|i| matches!(i.kind, PatternKind::Wildcard | PatternKind::Binding(_)))
            }
            _ => false,
        };
        (!every).then_some(p)
    }

    /// The variants `ty`, a form of a union, keeps (spec 2.24).
    fn kept(&self, ty: &Ty) -> Option<Vec<String>> {
        let mut ty = self.inf.shallow_keep(ty);
        while let Ty::Sized(base, ..) | Ty::Frozen(base, ..) = &ty {
            ty = self.inf.shallow_keep(base);
        }
        match ty {
            Ty::Variants(_, kept, _) => Some(kept),
            _ => None,
        }
    }

    /// The error type of the result `ty`, as written: a form of a union
    /// keeps its variants.
    fn kept_err(&self, ty: &Ty) -> Option<Ty> {
        match self.inf.shallow_keep(ty) {
            Ty::Result(_, err) => Some(*err),
            _ => None,
        }
    }
}

/// `first` missed of a column, before each of `rest`.
fn before(first: Missed, rest: Vec<Vec<Missed>>) -> Vec<Vec<Missed>> {
    (rest.into_iter())
        .map(|mut r| {
            r.insert(0, first.clone());
            r
        })
        .collect()
}
