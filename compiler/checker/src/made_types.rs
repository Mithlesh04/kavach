// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types made from other types (spec 2.24): `User without password` and
//! `User only id, name` are anonymous records (2.14) of the fields kept,
//! which keep their default values and `secret`. The values,
//! `u.without(password)` and `u.only(id)`, are in `made_values.rs`.

use crate::checker::{Checker, Shape};
use crate::decl_info::FieldInfo;
use crate::ty::{Made, MadeFrom, Ty};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What the checker keeps for these types while it works.
#[derive(Default)]
pub(crate) struct MadeTypes {
    /// Each record's type parameters and fields as written, so a form
    /// written before its record is collected can be worked out.
    records: HashMap<DefId, (Vec<DefId>, Vec<Field>)>,
    /// Each declared union's variant names, as written (`made_unions.rs`).
    pub(crate) unions: HashMap<DefId, Vec<String>>,
    /// Records being worked out, so one made from itself stops.
    busy: Vec<DefId>,
    pub(crate) facts: MadeFacts,
}

/// What running code needs (spec 2.24).
#[derive(Clone, Debug, Default)]
pub struct MadeFacts {
    /// The type of each `without` or `only` type written, by its span.
    pub types: HashMap<(u32, u32), Ty>,
    /// Each `u.without(…)` and `u.only(…)` of the built-in methods, by
    /// the call's span.
    pub calls: HashSet<(u32, u32)>,
    /// Each `changes.has(nick)` on a `partial` value, by the call's span.
    pub has: HashSet<(u32, u32)>,
    /// Each anonymous record shape's fields in the order first written
    /// (spec 2.14), by its names sorted and joined with `,`, with where
    /// that order is written.
    pub orders: HashMap<String, (u32, Vec<String>)>,
    /// The type each `json.decode` or `json.decode_value` reads, by the
    /// call's span, when it holds a form of a declared union, whose
    /// left-out variants it refuses (spec 2.24), or a value with a limit
    /// (`[Int]<max: 2>`, spec 2.12); the call's type has neither.
    pub decoded: HashMap<(u32, u32), Ty>,
    /// The same for each field of a record or variant, by its owner and
    /// name, beside `field_types`.
    pub fields: HashMap<(DefId, String), Ty>,
    /// The sides of an `assert`'s comparison that are made from a secret,
    /// by their spans: a failure shows them as `<secret>` (spec 8.7).
    pub secret_sides: HashSet<(u32, u32)>,
    /// The parts of contracts whose values a failure shows (spec 7.4), by
    /// their spans. A contract about a secret is in `secret_sides`.
    pub contract_values: HashSet<(u32, u32)>,
    /// Where a panic is about a secret, by span: it shows its values as
    /// `<secret>` (spec 8.7).
    pub secret_panics: HashSet<(u32, u32)>,
    /// The variables and parameters that hold a secret: a debugger shows
    /// them as `<secret>` (spec 8.7, 10.5).
    pub secret_vars: HashSet<DefId>,
}

impl MadeFacts {
    /// The parts of the contract `e` whose values its failure shows
    /// (spec 7.4), each once, in the order written: none when it is about
    /// a secret (8.7). `text` gives an expression's source.
    pub fn values_of<'e, 's>(
        &self,
        e: &'e kavach_ast::Expr,
        text: impl Fn(kavach_ast::Span) -> &'s str,
    ) -> Vec<&'e kavach_ast::Expr> {
        let mut parts = Vec::new();
        let at = |s: kavach_ast::Span| (s.start, s.end);
        if self.secret_sides.contains(&at(e.span)) || self.secret_panics.contains(&at(e.span)) {
            return parts;
        }
        kavach_ast::contract_parts(e, &mut parts);
        let mut seen = HashSet::new();
        parts.retain(|p| self.contract_values.contains(&at(p.span)) && seen.insert(text(p.span)));
        parts
    }

    /// Puts `items`, an anonymous record's fields, in the order they are
    /// shown (spec 2.14): as the shape was first written in the program,
    /// or by name for a shape never written.
    pub fn sort_fields<T>(&self, items: &mut [T], name: impl Fn(&T) -> &str) {
        let mut key: Vec<&str> = items.iter().map(&name).collect();
        key.sort_unstable();
        match self.orders.get(&key.join(",")) {
            Some((_, order)) => items.sort_by_key(|x| order.iter().position(|n| n == name(x))),
            None => items.sort_by(|a, b| name(a).cmp(name(b))),
        }
    }

    /// Puts `items`, some of the fields `all` of an anonymous record (a
    /// `partial` value leaves some out), in the order `all` are shown.
    pub fn sort_among<T>(&self, all: &[String], items: &mut [T], name: impl Fn(&T) -> &str) {
        let mut order: Vec<&str> = all.iter().map(|n| n.as_str()).collect();
        self.sort_fields(&mut order, |n| n);
        items.sort_by_key(|x| order.iter().position(|n| *n == name(x)));
    }

    /// Notes `names`, an anonymous record's fields in the order written
    /// at `at`; the order written first is kept.
    pub(crate) fn note_order(&mut self, at: u32, names: Vec<String>) {
        let mut key: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
        key.sort_unstable();
        let key = key.join(",");
        if self.orders.get(&key).is_none_or(|(first, _)| at < *first) {
            self.orders.insert(key, (at, names));
        }
    }
}

/// The fields of a made type with other names in JSON (spec 2.12),
/// sorted, as equal types have equal names.
pub(crate) fn json_names<'f>(
    fields: impl IntoIterator<Item = &'f FieldInfo>,
) -> Vec<(String, Vec<String>)> {
    let mut names: Vec<(String, Vec<String>)> = (fields.into_iter())
        .filter(|f| !f.json.is_empty())
        .map(|f| (f.name.clone(), f.json.clone()))
        .collect();
    names.sort();
    names
}

impl Checker<'_> {
    /// Notes every record's fields as written, before any type is worked
    /// out: a form may name a record declared later (spec 2.24).
    pub(crate) fn note_made_records(&mut self, file: &File) {
        for item in &file.items {
            let ItemKind::Type(t) = &item.kind else {
                continue;
            };
            let Some(&def) = self.decl.get(&t.name.span.start) else {
                continue;
            };
            match &t.body {
                TypeBody::Record(r) => {
                    let generics = (t.generics.iter())
                        .filter_map(|g| self.decl.get(&g.name.span.start).copied())
                        .collect();
                    self.made.records.insert(def, (generics, r.fields.clone()));
                }
                TypeBody::Union(vs) => {
                    let names = vs.iter().map(|v| v.name.name.clone()).collect();
                    self.made.unions.insert(def, names);
                }
                TypeBody::Alias(_) => {}
            }
        }
    }

    /// `base without a, b` or `base only a, b` (spec 2.24).
    pub(crate) fn made_type(
        &mut self,
        t: &TypeExpr,
        base: &TypeExpr,
        only: bool,
        names: &[Ident],
        self_ty: Option<&Ty>,
    ) -> Ty {
        let lowered = self.lower(base, self_ty);
        let ty = self.made_from(&lowered, base.span, t.span, only, names);
        self.made
            .facts
            .types
            .insert((t.span.start, t.span.end), ty.clone());
        ty
    }

    /// `ty` with the fields `names` left out, or with only those: an
    /// anonymous record marked with what it was made from. `at` is where
    /// `ty` is written, and `whole` the whole form.
    pub(crate) fn made_from(
        &mut self,
        ty: &Ty,
        at: Span,
        whole: Span,
        only: bool,
        names: &[Ident],
    ) -> Ty {
        if let Some(made) = self.made_union(ty, whole, only, names) {
            return made;
        }
        let word = if only { "only" } else { "without" };
        let Some((fields, from)) = self.fields_to_make_from(ty, at, word, names) else {
            return Ty::Error;
        };
        let mut seen: Vec<&str> = Vec::new();
        for n in names {
            if seen.contains(&n.name.as_str()) {
                let message = format!("the field `{}` is written twice", n.name);
                self.error(n.span, Code::Duplicate, message);
                return Ty::Error;
            }
            seen.push(&n.name);
            if !fields.iter().any(|f| f.name == n.name) {
                let shown = self.show(ty);
                let list: Vec<String> = fields.iter().map(|f| format!("`{}`", f.name)).collect();
                let message = format!(
                    "`{shown}` has no field `{}`; its fields are {}",
                    n.name,
                    list.join(", ")
                );
                self.error(n.span, Code::NoField, message);
                return Ty::Error;
            }
        }
        let kept: Vec<&FieldInfo> = (fields.iter())
            .filter(|f| seen.contains(&f.name.as_str()) == only)
            .collect();
        let written = format!("{} {word} {}", self.show_in(ty), seen.join(", "));
        if kept.is_empty() {
            let message = format!("`{written}` leaves no field (spec 2.24)");
            self.error(whole, Code::NoField, message);
            return Ty::Error;
        }
        let mut fs: Vec<(String, Ty)> = kept
            .iter()
            .map(|f| (f.name.clone(), f.ty.clone()))
            .collect();
        // Shown in the order of the type it is made from (spec 2.14).
        let order = fs.iter().map(|(n, _)| n.clone()).collect();
        self.made.facts.note_order(whole.start, order);
        fs.sort_by(|a, b| a.0.cmp(&b.0));
        let made = MadeFrom {
            written,
            record: from,
            defaults: (kept.iter().filter(|f| f.has_default))
                .map(|f| f.name.clone())
                .collect(),
            secret: (kept.iter().filter(|f| f.secret))
                .map(|f| f.name.clone())
                .collect(),
            json: json_names(kept.iter().copied()),
            // A form of a `partial` type is one too (spec 2.24).
            partial: self.clearable_in(ty).map(|c| {
                (c.into_iter())
                    .filter(|n| kept.iter().any(|f| f.name == *n))
                    .collect()
            }),
        };
        Ty::Anon(fs, Made(Some(Arc::new(made))))
    }

    /// The fields of `ty`, the type before `without` or `only`, and the
    /// declared record they come from; `None` after an error.
    pub(crate) fn fields_to_make_from(
        &mut self,
        ty: &Ty,
        at: Span,
        word: &str,
        names: &[Ident],
    ) -> Option<(Vec<FieldInfo>, Option<DefId>)> {
        let shown = self.show(ty);
        let message = match self.inf.resolve_keep(ty) {
            Ty::Error => return None,
            Ty::Adt(def, args) => match self.fields_of_record(def, &args) {
                Some(fields) => return Some((fields, Some(def))),
                None => {
                    format!("`{shown}` is not a record, so it has no fields to keep (spec 2.24)")
                }
            },
            Ty::Anon(fs, made) => {
                let m = made.0.as_ref();
                let mut fields: Vec<FieldInfo> = (fs.into_iter())
                    .map(|(name, ty)| FieldInfo {
                        has_default: made.has_default(&name),
                        secret: made.is_secret(&name),
                        json: made.json_names(&name).to_vec(),
                        name,
                        ty,
                        is_pub: true,
                        read_only: false,
                    })
                    .collect();
                self.made.facts.sort_fields(&mut fields, |f| &f.name);
                return Some((fields, m.and_then(|m| m.record)));
            }
            Ty::Param(_) => format!(
                "`{shown}` is a type parameter, so its fields aren't known here: `{word}` takes a record whose fields are known (spec 2.24)"
            ),
            Ty::Optional(_) => {
                let names: Vec<&str> = names.iter().map(|n| n.name.as_str()).collect();
                let inner = shown.trim_end_matches('?');
                let result = match word {
                    "partial" => format!("partial {inner}"),
                    _ => format!("{inner} {word} {}", names.join(", ")),
                };
                format!(
                    "`{shown}` is an optional: `{word}` takes the type itself (spec 2.24)\nhelp: make the result optional, `({result})?`"
                )
            }
            _ => format!("`{shown}` is not a record, so it has no fields to keep (spec 2.24)"),
        };
        self.error(at, Code::TypeMismatch, message);
        None
    }

    /// The fields of record `def` with type arguments `args`, worked out
    /// now when the record isn't collected yet; `None` for another type.
    fn fields_of_record(&mut self, def: DefId, args: &[Ty]) -> Option<Vec<FieldInfo>> {
        let (generics, fields) = match self.types.get(&def).map(|t| &t.shape) {
            Some(Shape::Record(fs)) => (self.types[&def].generics.clone(), fs.clone()),
            _ => {
                let (generics, written) = self.made.records.get(&def)?.clone();
                if self.made.busy.contains(&def) {
                    return None;
                }
                self.made.busy.push(def);
                let self_ty = Ty::Adt(def, generics.iter().map(|g| Ty::Param(*g)).collect());
                let fields = self.field_infos(&written, &self_ty);
                self.made.busy.pop();
                (generics, fields)
            }
        };
        let subst: HashMap<DefId, Ty> = generics.into_iter().zip(args.iter().cloned()).collect();
        Some(
            (fields.into_iter())
                .map(|f| FieldInfo {
                    ty: self.inf.subst(&f.ty, &subst),
                    ..f
                })
                .collect(),
        )
    }

    /// The message for a whole record `d` given where a shape made from
    /// it, with fields `kept`, is expected: the help names the call that
    /// leaves the other fields out (spec 2.24).
    pub(crate) fn whole_record(
        &self,
        e: &Expr,
        d: DefId,
        kept: &[(String, Ty)],
        want: &str,
        got: &str,
    ) -> String {
        let value = match &e.kind {
            ExprKind::Name(id) => id.name.clone(),
            _ => "x".to_string(),
        };
        let all: Vec<String> = match self.types.get(&d).map(|t| &t.shape) {
            Some(Shape::Record(fs)) => fs.iter().map(|f| f.name.clone()).collect(),
            _ => Vec::new(),
        };
        let dropped: Vec<&str> = (all.iter())
            .filter(|n| !kept.iter().any(|(k, _)| k == *n))
            .map(|n| n.as_str())
            .collect();
        let call = match dropped.is_empty() {
            true => {
                let kept: Vec<&str> = kept.iter().map(|(n, _)| n.as_str()).collect();
                format!("{value}.only({})", kept.join(", "))
            }
            false => format!("{value}.without({})", dropped.join(", ")),
        };
        format!(
            "expected `{want}`, found `{got}`: a whole `{got}` doesn't fit, so the fields left out are always named in the code (spec 2.24)\nhelp: write `{call}`"
        )
    }
}
