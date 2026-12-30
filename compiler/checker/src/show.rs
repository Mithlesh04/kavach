// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types for messages, as people write them, and types with their
//! unknown parts settled.

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Made, Ty};

impl Checker<'_> {
    /// A type as a part of `?` or `|`: a function type in parentheses,
    /// as code must write it there (2.7).
    fn show_part(&self, ty: &Ty) -> String {
        match self.inf.resolve_keep(ty) {
            Ty::Fn(..) => format!("({})", self.show_in(ty)),
            _ => self.show_in(ty),
        }
    }

    /// A type as people write it, for messages. A type made with
    /// `without` or `only` shows as written, then its fields (spec 2.24):
    /// `` `User only id, name`, that is `(id: Int, name: String)` ``, so
    /// messages that quote a type in backticks read right.
    pub(crate) fn show(&self, ty: &Ty) -> String {
        match self.inf.resolve_keep(ty) {
            Ty::Anon(fs, made) if made.written().is_some() => {
                let written = made.written().unwrap_or_default();
                format!("{written}`, that is `{}", self.show_fields(&fs, &made))
            }
            // Then its variants (2.24): `DbError.Conflict | DbError.Down`.
            Ty::Variants(u, kept, made) => {
                let union = self.show_in(&u);
                let union = union.split('<').next().unwrap_or_default().to_string();
                let variants: Vec<String> = kept.iter().map(|v| format!("{union}.{v}")).collect();
                let written = made.written().unwrap_or_default();
                format!("{written}`, that is `{}", variants.join(" | "))
            }
            _ => self.show_in(ty),
        }
    }

    /// An anonymous record's fields: `(id: Int, secret key: String, nick?:
    /// String)`.
    /// They show in the order first written (spec 2.14).
    pub(crate) fn show_fields(&self, fs: &[(String, Ty)], made: &Made) -> String {
        let mut fs: Vec<&(String, Ty)> = fs.iter().collect();
        self.made.facts.sort_fields(&mut fs, |f| &f.0);
        let shown: Vec<String> = (fs.into_iter())
            .map(|(n, t)| {
                // As the record it is made from declares it (2.24).
                let secret = if made.is_secret(n) { "secret " } else { "" };
                let json = json_as(made, n);
                match self.inf.resolve_keep(t) {
                    Ty::Optional(inner) if made.has_default(n) => {
                        format!("{secret}{n}?: {}{json}", self.show_in(&inner))
                    }
                    _ => format!("{secret}{n}: {}{json}", self.show_in(t)),
                }
            })
            .collect();
        format!("({})", shown.join(", "))
    }

    /// "built-in " before a built-in type's name when the program has a
    /// type of that name too (spec 1.15): "expected `Task`, found
    /// `built-in Task<Int>`".
    fn built_in(&self, name: &str) -> &'static str {
        match self.res.own_types.contains(name) {
            true => "built-in ",
            false => "",
        }
    }

    /// [`Checker::show`] for a program to read (`std.reflect`): the type
    /// as code writes it.
    pub(crate) fn show_written(&self, ty: &Ty) -> String {
        self.show(ty).replace("built-in ", "")
    }

    /// A type inside another, for messages: one made with `without` or
    /// `only` shows as written.
    pub(crate) fn show_in(&self, ty: &Ty) -> String {
        let list = |ts: &[Ty]| {
            ts.iter()
                .map(|t| self.show_in(t))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let args = |ts: &[Ty]| {
            if ts.is_empty() {
                String::new()
            } else {
                format!("<{}>", list(ts))
            }
        };
        match self.inf.resolve_keep(ty) {
            Ty::Prim(p) => p.name().to_string(),
            Ty::Unit => "nothing".to_string(),
            Ty::Never => "never".to_string(),
            Ty::Error => "?".to_string(),
            Ty::List(t) => format!("[{}]", self.show_in(&t)),
            Ty::Set(t) => format!("{}Set<{}>", self.built_in("Set"), self.show_in(&t)),
            Ty::Map(k, v) => format!("{{{}: {}}}", self.show_in(&k), self.show_in(&v)),
            // `String | Int | none`: `(String | Int)?` reads as a tuple.
            Ty::Optional(t) if matches!(self.inf.resolve(&t), Ty::Union(_)) => {
                format!("{} | none", self.show_in(&t))
            }
            // `(fn() -> Int)?`: `fn() -> Int?` gives an optional.
            Ty::Optional(t) => format!("{}?", self.show_part(&t)),
            Ty::Union(ts) => (ts.iter())
                .map(|t| self.show_part(t))
                .collect::<Vec<_>>()
                .join(" | "),
            Ty::Range(t) => format!("{}Range<{}>", self.built_in("Range"), self.show_in(&t)),
            Ty::Tuple(ts) => format!("({})", list(&ts)),
            Ty::Anon(_, made) | Ty::Variants(_, _, made) if made.written().is_some() => {
                made.written().unwrap_or_default().to_string()
            }
            Ty::Variants(base, ..) => self.show_in(&base),
            Ty::Anon(fs, made) => self.show_fields(&fs, &made),
            Ty::Fn(ps, r, limit) => {
                let uses = match limit.as_deref() {
                    None => String::new(),
                    Some([one]) => format!(" uses {one}"),
                    Some(caps) => format!(" uses ({})", caps.join(", ")),
                };
                match *r {
                    Ty::Result(o, e) => format!(
                        "fn({}) -> {} ! {}{uses}",
                        list(&ps),
                        self.show_in(&o),
                        self.show_in(&e)
                    ),
                    r => format!("fn({}) -> {}{uses}", list(&ps), self.show_in(&r)),
                }
            }
            Ty::Adt(d, ts) => {
                // Numbers with their names (spec 2.9).
                let generics = self.generic_list(d);
                let shown: Vec<String> = (ts.iter().enumerate())
                    .map(
                        |(i, t)| match generics.get(i).filter(|g| self.is_num_param(**g)) {
                            Some(g) => format!("{}: {}", self.def_name(*g), self.show_in(t)),
                            None => self.show_in(t),
                        },
                    )
                    .collect();
                match shown.is_empty() {
                    true => self.def_name(d).to_string(),
                    false => format!("{}<{}>", self.def_name(d), shown.join(", ")),
                }
            }
            Ty::Num(n) => n.to_string(),
            Ty::Sized(base, kind, n) => {
                let n = self.size_shown(kind, &n);
                match self.inf.resolve_keep(&base) {
                    Ty::List(_) | Ty::Map(..) => format!("{}<{n}>", self.show_in(&base)),
                    Ty::Set(t) => format!("Set<{}, {n}>", self.show_in(&t)),
                    Ty::Builtin(name, ts) if !ts.is_empty() => {
                        format!("{name}<{}, {n}>", list(&ts))
                    }
                    Ty::Adt(d, ts) => format!("{}<{}, {n}>", self.def_name(d), list(&ts)),
                    other => format!("{}<{n}>", self.show_in(&other)),
                }
            }
            // As it is written: `Task<()>` (spec 9.1).
            Ty::Builtin("Task", ts) if self.gives_nothing(&ts) => {
                format!("{}Task<()>", self.built_in("Task"))
            }
            Ty::Builtin(n, ts) => format!("{}{n}{}", self.built_in(n), args(&ts)),
            Ty::Frozen(t, _, key) => {
                let key = key.map_or(String::new(), |k| format!(", {}", self.show_in(&k)));
                let word = self.built_in("Frozen");
                format!("{word}Frozen<{}{key}>", self.show_in(&t))
            }
            Ty::Param(d) => self.def_name(d).to_string(),
            Ty::Result(o, _) => self.show_in(&o),
            Ty::Var(v) => match self.inf.kind(v) {
                VarKind::IntLiteral => "Int".to_string(),
                VarKind::WideLiteral => "BigInt".to_string(),
                VarKind::FloatLiteral => "Float".to_string(),
                VarKind::Any => "_".to_string(),
            },
        }
    }

    /// Whether `of`, what a `Task` is of, is nothing, also of one that
    /// can fail.
    fn gives_nothing(&self, of: &[Ty]) -> bool {
        match of {
            [Ty::Result(ok, _)] => self.inf.resolve(ok) == Ty::Unit,
            [t] => self.inf.resolve(t) == Ty::Unit,
            _ => false,
        }
    }

    /// `ty` with every variable replaced, number literals defaulting to
    /// `Int` and `Float`, and unknowns becoming `Error`.
    pub(crate) fn defaulted(&self, ty: &Ty) -> Ty {
        let resolved = self.inf.resolve_plain(ty);
        self.default_vars(&resolved)
    }

    fn default_vars(&self, ty: &Ty) -> Ty {
        let d = |t: &Ty| Box::new(self.default_vars(t));
        let all = |ts: &[Ty]| ts.iter().map(|t| self.default_vars(t)).collect();
        match ty {
            Ty::Var(v) => self.inf.kind(*v).own().map_or(Ty::Error, Ty::Prim),
            Ty::List(t) => Ty::List(d(t)),
            Ty::Set(t) => Ty::Set(d(t)),
            Ty::Optional(t) => Ty::Optional(d(t)),
            Ty::Range(t) => Ty::Range(d(t)),
            Ty::Map(k, v) => Ty::Map(d(k), d(v)),
            Ty::Result(o, e) => Ty::Result(d(o), d(e)),
            Ty::Tuple(ts) => Ty::Tuple(all(ts)),
            Ty::Anon(fs, m) => Ty::Anon(
                fs.iter()
                    .map(|(n, t)| (n.clone(), self.default_vars(t)))
                    .collect(),
                m.clone(),
            ),
            Ty::Fn(ps, r, u) => Ty::Fn(all(ps), d(r), u.clone()),
            Ty::Adt(id, ts) => Ty::Adt(*id, all(ts)),
            Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
            other => other.clone(),
        }
    }
}

/// ` as "userId"` after the type of field `name` when it has another name
/// in JSON, or ` as "userId" | "user_id"` (spec 2.12), which makes its
/// record another type.
fn json_as(made: &Made, name: &str) -> String {
    let names: Vec<String> = (made.json_names(name).iter())
        .map(|j| format!("\"{j}\""))
        .collect();
    match names.is_empty() {
        true => String::new(),
        false => format!(" as {}", names.join(" | ")),
    }
}
