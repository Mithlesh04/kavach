// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Json` in the checker (spec 2.12): literals that become a `Json` where
//! one is expected, and which types can be read back from JSON. Every
//! value can be written as JSON (decision 0132).

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{Expr, ExprKind, StrPart, UnaryOp};
use kavach_resolver::DefId;

const STRING: Ty = Ty::Prim(Prim::String);

/// Why a type that holds an `Unknown` is never read from JSON (2.23).
const UNKNOWN_JSON: &str = "an `Unknown` can't be read from JSON, as reading has no type to read it with (spec 2.23)\nhelp: JSON whose shape isn't known is read as `Json`: write `Json` where `Unknown` is, as `json.decode<{String: Json}>(text)`";

/// Whether `e` is written as a literal that can become a `Json`.
pub fn json_literal_kind(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Str(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::List(_)
        | ExprKind::Map(_) => true,
        ExprKind::Unary(UnaryOp::Neg, x) => matches!(
            x.kind,
            ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_)
        ),
        _ => false,
    }
}

impl Checker<'_> {
    /// Whether `t` is the built-in `Json` type.
    pub(crate) fn is_json(&self, t: &Ty) -> bool {
        let json = self.builtin_ty("Json");
        json != Ty::Error && self.inf.resolve(t) == json
    }

    /// `e`, a literal where a `Json` is expected: it becomes one.
    pub(crate) fn json_literal(&mut self, e: &Expr, json: &Ty) -> Ty {
        match &e.kind {
            ExprKind::List(items) => {
                for item in items {
                    self.json_item(item, json);
                }
            }
            ExprKind::Map(pairs) => {
                for (key, value) in pairs {
                    self.check_expect(key, &STRING);
                    self.json_item(value, json);
                }
            }
            ExprKind::Str(parts) => {
                for part in parts {
                    if let StrPart::Expr(x) = part {
                        self.value(x, None);
                    }
                }
            }
            // A number keeps its digits, whatever its size (decision 0071).
            _ => {}
        }
        json.clone()
    }

    /// An item or field value inside a `Json` literal: another literal,
    /// or any value, which `json.of` converts (decision 0132).
    pub(crate) fn json_item(&mut self, e: &Expr, json: &Ty) {
        if json_literal_kind(e) {
            self.infer(e, Some(json));
            return;
        }
        self.value(e, None);
    }

    /// Why values of type `t` can't be read from JSON, or `None` when they
    /// can (spec 2.12): a function, task, channel, file or socket is
    /// written as its printed form, one way only (decision 0132). A
    /// message that says why is a `type-mismatch` (spec 13.6).
    pub(crate) fn not_decodable(&self, t: &Ty) -> Option<String> {
        self.decodable_in(t, &mut Vec::new())
    }

    fn decodable_in(&self, t: &Ty, seen: &mut Vec<DefId>) -> Option<String> {
        let t = self.inf.resolve(t);
        match &t {
            Ty::Prim(_) | Ty::Param(_) | Ty::Error | Ty::Var(_) => None,
            // Reading has no type to read an `Unknown` with (spec 2.23).
            t if t.is_unknown() => Some(UNKNOWN_JSON.to_string()),
            Ty::List(x) | Ty::Set(x) | Ty::Optional(x) => self.decodable_in(x, seen),
            Ty::Tuple(ts) => ts.iter().find_map(|t| self.decodable_in(t, seen)),
            // An anonymous record, such as `User without password` (2.24).
            Ty::Anon(fs, _) => fs.iter().find_map(|(_, t)| self.decodable_in(t, seen)),
            // An inline union whose members' JSON looks alike (spec 2.6).
            Ty::Union(ms) => {
                (ms.iter().find_map(|t| self.decodable_in(t, seen))).or_else(|| self.json_alike(ms))
            }
            // Keys are JSON text, read back as the key type (decision 0132).
            Ty::Map(k, v) => self
                .decodable_in(k, seen)
                .or_else(|| self.decodable_in(v, seen)),
            Ty::Adt(def, _) if seen.contains(def) || self.is_json(&t) => None,
            Ty::Adt(def, _) => {
                seen.push(*def);
                let name = self.res.defs[*def].name.clone();
                let fields = match self.types.get(def).map(|i| &i.shape) {
                    Some(Shape::Record(fields)) => fields.clone(),
                    Some(Shape::Union(variants)) => {
                        variants.iter().flat_map(|v| v.fields.clone()).collect()
                    }
                    _ => {
                        return Some(format!("`{name}` can't be read from JSON (spec 2.12)"));
                    }
                };
                fields.iter().find_map(|f| self.decodable_in(&f.ty, seen))
            }
            other => Some(format!(
                "`{}` can't be read from JSON: it is written as its printed form, one way only (spec 2.12)",
                self.show(other)
            )),
        }
    }

    /// Two members of an inline union whose JSON looks the same, so
    /// `json.decode` can't tell them apart (spec 2.6).
    fn json_alike(&self, members: &[Ty]) -> Option<String> {
        let forms: Vec<String> = members.iter().map(|m| self.json_form(m)).collect();
        let (i, j) = (0..forms.len())
            .flat_map(|i| (i + 1..forms.len()).map(move |j| (i, j)))
            .find(|&(i, j)| forms[i] == forms[j])?;
        Some(format!(
            "`{}` and `{}` look the same in JSON, so `json.decode` can't tell them apart: keep one of them in the union (spec 2.6)",
            self.show(&members[i]),
            self.show(&members[j])
        ))
    }

    /// How a value of type `t` looks in JSON, for `json_alike`.
    fn json_form(&self, t: &Ty) -> String {
        match self.inf.resolve(t) {
            Ty::Prim(p) if p.is_int() || p == Prim::BigInt => "whole".to_string(),
            Ty::Prim(Prim::Float | Prim::Float32 | Prim::Decimal | Prim::Places(..)) => {
                "fraction".to_string()
            }
            Ty::List(x) | Ty::Set(x) => format!("[{}]", self.json_form(&x)),
            Ty::Optional(x) => format!("{}?", self.json_form(&x)),
            Ty::Map(_, v) => format!("{{{}}}", self.json_form(&v)),
            other => self.show(&other),
        }
    }

    /// Why `t` has no JSON Schema (spec 2.12), looking inside records,
    /// unions, lists, optionals and maps; `None` when it has one. A record
    /// or union that holds itself has none: its schema would never end.
    pub(crate) fn no_schema(&self, t: &Ty) -> Option<String> {
        self.schema_in(t, false, &mut Vec::new(), &mut Vec::new())
    }

    /// Why `ask<T>` can't answer with `t`: it is or holds `Bytes`, a type
    /// with no schema, or one that holds itself (spec 8.4). Dicts and
    /// tuples travel in a shape of their own.
    pub(crate) fn no_ask_schema(&self, t: &Ty) -> Option<String> {
        self.schema_in(t, true, &mut Vec::new(), &mut Vec::new())
    }

    /// `ask`: for `no_ask_schema`; `open`: the records and unions being
    /// looked into; `done`: those found to have a schema.
    fn schema_in(
        &self,
        t: &Ty,
        ask: bool,
        open: &mut Vec<DefId>,
        done: &mut Vec<DefId>,
    ) -> Option<String> {
        let t = self.inf.resolve(t);
        match &t {
            Ty::Prim(Prim::Bytes) if ask => Some(
                "`ask` can't answer with `Bytes`, as models write their base64 badly: ask for text (spec 8.4)".into(),
            ),
            Ty::Prim(Prim::BigInt) => Some(
                "`BigInt` has no JSON Schema, as it has no limits: write a type with limits, such as `Int<bits: 256>`, or `String` (spec 2.12)".into(),
            ),
            Ty::Prim(_) | Ty::Param(_) | Ty::Error | Ty::Var(_) => None,
            t if t.is_unknown() => (!ask).then(|| UNKNOWN_JSON.to_string()),
            Ty::List(x) | Ty::Optional(x) => self.schema_in(x, ask, open, done),
            Ty::Map(k, v) if self.inf.resolve(k) == STRING => self.schema_in(v, ask, open, done),
            Ty::Map(k, v) if ask => {
                ([k, v].into_iter()).find_map(|x| self.schema_in(x, ask, open, done))
            }
            Ty::Tuple(xs) if ask => xs.iter().find_map(|x| self.schema_in(x, ask, open, done)),
            Ty::Anon(fs, _) => (fs.iter()).find_map(|(_, x)| self.schema_in(x, ask, open, done)),
            // `Json` is any JSON value: `{}`.
            Ty::Adt(..) if self.is_json(&t) => None,
            Ty::Adt(def, args) => {
                // Type arguments first: `Page<Node>` holds what `Node` does.
                let why = args.iter().find_map(|a| self.schema_in(a, ask, open, done));
                if why.is_some() || done.contains(def) {
                    return why;
                }
                if open.contains(def) {
                    let name = &self.res.defs[*def].name;
                    return Some(format!(
                        "`{name}` holds itself, so its JSON Schema would never end (spec 2.12)"
                    ));
                }
                let fields = match self.types.get(def).map(|i| &i.shape) {
                    Some(Shape::Record(fields)) => fields.clone(),
                    Some(Shape::Union(variants)) => {
                        variants.iter().flat_map(|v| v.fields.clone()).collect()
                    }
                    _ => return None,
                };
                open.push(*def);
                let why = (fields.iter()).find_map(|f| self.schema_in(&f.ty, ask, open, done));
                open.pop();
                if why.is_none() {
                    done.push(*def);
                }
                why
            }
            Ty::Set(_) | Ty::Fn(..) if ask => Some(format!(
                "`ask` can't answer with `{}`: a set or a function has no JSON Schema (spec 8.4)",
                self.show(&t)
            )),
            _ if ask => None,
            other => Some(format!(
                "`{}` has no JSON Schema: dicts without `String` keys, sets, tuples and functions have none, even inside a record (spec 2.12)",
                self.show(other)
            )),
        }
    }
}
