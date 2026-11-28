// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode<T>` and `json.decode_value<T>` (spec 2.12): JSON into a
//! typed value, strict about kinds, with defaults and `none` for missing
//! fields. Native code decodes the same way (`rt_json_decode.rs`), with the
//! same messages (`kavach_runtime_core::json::expected`).

use crate::calls::Args;
use crate::enums::is_carried;
use crate::generics::subst;
use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::{TypeBody, VariantValue};
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefId;
use kavach_runtime_core::Decimal;
use kavach_runtime_core::json::dates::{self, Kind};
use kavach_runtime_core::json::{self, Limits, Tree, expected, path_field, path_item};
use std::collections::HashMap;
use std::rc::Rc;

type Decoded<'a> = Result<Value<'a>, Flow<'a>>;

thread_local! {
    /// While `json.decode` decodes: the problems found so far, each where
    /// and what was wanted. Decoding then goes on after one, so the error
    /// lists every problem (spec 2.12, decision 0086).
    static PROBLEMS: std::cell::RefCell<Option<Vec<(String, String)>>> =
        const { std::cell::RefCell::new(None) };
    /// Whether decoding skips fields its type doesn't have: `json.decode`
    /// sets it from `unknown` (decision 0096); other readers, such as an
    /// agent's saved state, skip them.
    static IGNORE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// How many problems are noted so far, to try an inline union's member
/// and take its problems back (`members.rs`).
pub(crate) fn problems_noted() -> Option<usize> {
    PROBLEMS.with(|p| p.borrow().as_ref().map(Vec::len))
}

/// Takes back the problems noted after `noted`.
pub(crate) fn take_back_problems(noted: Option<usize>) {
    PROBLEMS.with(|p| {
        if let (Some(all), Some(n)) = (p.borrow_mut().as_mut(), noted) {
            all.truncate(n);
        }
    });
}

impl<'a> Interp<'a> {
    /// `json.decode<T>(text, limits…)` or `json.decode_value<T>(j)`; `ty` is
    /// the call's type, `T ! JsonError`.
    pub(crate) fn json_decode(&mut self, name: &str, args: Args<'a>, ty: Option<Ty>) -> Eval<'a> {
        let Some(Ty::Result(t, _)) = ty else {
            return Ok(Value::Unit);
        };
        let names: &[&str] = match name {
            "decode" => &["text", "max_depth", "max_bytes", "max_fields", "unknown"],
            _ => &["value", "unknown"],
        };
        let a = crate::json::arrange(args, names);
        let ignore = matches!(
            a.last(),
            Some(Some(Value::Variant { name, .. })) if &**name == "Ignore"
        );
        let tree = if name == "decode" {
            let text = match &a[0] {
                Some(Value::Str(s)) => s.clone(),
                _ => Rc::default(),
            };
            let d = Limits::default();
            let limits = Limits {
                max_depth: crate::json::int_or(&a[1], d.max_depth),
                max_bytes: crate::json::int_or(&a[2], d.max_bytes),
                max_fields: crate::json::int_or(&a[3], d.max_fields),
                comments: false,
            };
            json::parse(&text, &limits).map_err(|e| Flow::Fail(self.json_error(e)))?
        } else {
            a[0].as_ref().map_or(Tree::Null, crate::json::json_tree)
        };
        self.decode_tree(&tree, &t, ignore)
    }

    /// `tree` decoded as `t`, listing every problem, then the invariants.
    pub(crate) fn decode_tree(&mut self, tree: &Tree, t: &Ty, ignore: bool) -> Eval<'a> {
        PROBLEMS.with(|p| *p.borrow_mut() = Some(Vec::new()));
        IGNORE.with(|i| i.set(ignore));
        let decoded = self.decode(tree, t, "");
        IGNORE.with(|i| i.set(true));
        let mut problems = PROBLEMS.with(|p| p.borrow_mut().take()).unwrap_or_default();
        let value = decoded?;
        // Once the shapes fit, the invariants (spec 7.3).
        if problems.is_empty() {
            self.invariants_broken(&value, "", &mut problems)?;
        }
        match problems.is_empty() {
            true => Ok(value),
            false => Err(Flow::Fail(self.invalid(&problems))),
        }
    }

    /// A `JsonError.Invalid` listing `problems` (spec 2.12).
    pub(crate) fn invalid(&self, problems: &[(String, String)]) -> Value<'a> {
        let list = problems
            .iter()
            .map(|(path, want)| Value::Record {
                def: self.c.resolution.std_type("JsonProblem").unwrap_or(0),
                name: Rc::from("JsonProblem"),
                fields: vec![
                    Field {
                        name: Rc::from("path"),
                        value: self.str_value(path),
                        secret: false,
                    },
                    Field {
                        name: Rc::from("expected"),
                        value: self.str_value(want),
                        secret: false,
                    },
                ],
                life: None,
            })
            .collect();
        let fields = vec![("problems", Value::List(Rc::new(list)))];
        self.builtin_variant("JsonError", "Invalid", fields)
    }

    /// A problem at `path`, where decoding wanted `want`: noted, with an
    /// empty value in its place, while every problem is collected;
    /// otherwise the error at once.
    pub(crate) fn problem(&self, path: &str, want: &str) -> Decoded<'a> {
        let noted = PROBLEMS.with(|p| match p.borrow_mut().as_mut() {
            Some(all) => {
                all.push((path.to_string(), want.to_string()));
                true
            }
            None => false,
        });
        match noted {
            true => Ok(Value::Unit),
            false => Err(Flow::Fail(
                self.invalid(&[(path.to_string(), want.to_string())]),
            )),
        }
    }

    /// Notes each invariant decoded `value` (of a record, or holding
    /// records) breaks, with the record's path.
    fn invariants_broken(
        &mut self,
        value: &Value<'a>,
        path: &str,
        out: &mut Vec<(String, String)>,
    ) -> Result<(), Flow<'a>> {
        match value {
            Value::Record { fields, .. } => {
                for text in self.broken_invariants(value)? {
                    out.push((path.to_string(), format!("invariant `{text}`")));
                }
                for f in fields.clone() {
                    self.invariants_broken(&f.value, &path_field(path, &f.name), out)?;
                }
            }
            Value::Variant { name, fields, .. } => {
                let at = path_field(path, name);
                for f in fields.clone() {
                    self.invariants_broken(&f.value, &path_field(&at, &f.name), out)?;
                }
            }
            Value::List(items) => {
                for (i, v) in items.clone().iter().enumerate() {
                    self.invariants_broken(v, &path_item(path, i), out)?;
                }
            }
            Value::Tuple(items) => {
                for (i, v) in items.clone().iter().enumerate() {
                    self.invariants_broken(v, &path_item(path, i), out)?;
                }
            }
            Value::Map(m) => {
                for (k, v) in m.entries.clone().iter() {
                    let key = match k {
                        Value::Str(s) => s.to_string(),
                        _ => String::new(),
                    };
                    self.invariants_broken(v, &path_field(path, &key), out)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn decode(&mut self, t: &Tree, ty: &Ty, path: &str) -> Decoded<'a> {
        let wrong = |want: &str| self.problem(path, want);
        match (ty, t) {
            (Ty::Prim(Prim::Bool), Tree::Bool(b)) => Ok(Value::Bool(*b)),
            (Ty::Prim(Prim::Bool), _) => wrong(expected::BOOL),
            (Ty::Prim(Prim::String), Tree::Text(s)) => Ok(self.str_value(s)),
            (Ty::Prim(Prim::String), _) => wrong(expected::TEXT),
            // Base64 text, either alphabet, padded or not (spec 2.12).
            (Ty::Prim(Prim::Bytes), Tree::Text(s)) => {
                match kavach_runtime_core::base64::from_json(s) {
                    Some(b) => Ok(Value::Bytes(b.into())),
                    None => wrong(expected::BYTES),
                }
            }
            (Ty::Prim(Prim::Bytes), _) => wrong(expected::BYTES),
            (Ty::Prim(Prim::Char), Tree::Text(s)) if s.chars().count() == 1 => {
                Ok(Value::Char(s.chars().next().unwrap_or(' ')))
            }
            (Ty::Prim(Prim::Char), _) => wrong(expected::CHAR),
            (Ty::Prim(Prim::Float32), Tree::Int(n)) => Ok(Value::Float32(*n as f32)),
            (Ty::Prim(Prim::Float32), Tree::Float(f)) => Ok(Value::Float32(*f as f32)),
            (Ty::Prim(Prim::Float), Tree::Int(n)) => Ok(Value::Float(*n as f64)),
            (Ty::Prim(Prim::Float), Tree::Float(f)) => Ok(Value::Float(*f)),
            (Ty::Prim(Prim::Decimal), Tree::Int(n)) => {
                Ok(Value::Decimal(Decimal::from_int(*n as i128)))
            }
            (Ty::Prim(Prim::Decimal), Tree::Float(f)) => Ok(Value::Decimal(
                Decimal::parse(&kavach_runtime_core::format_float(*f))
                    .unwrap_or(Decimal::from_int(0)),
            )),
            // A number kept by its digits (decision 0071): a `Float` takes
            // the nearest, a `Decimal` takes it exactly.
            (Ty::Prim(Prim::Float), Tree::Number(text)) => match text.parse::<f64>() {
                Ok(f) if f.is_finite() => Ok(Value::Float(f)),
                _ => wrong(&expected::float("Float")),
            },
            (Ty::Prim(Prim::Float32), Tree::Number(text)) => match text.parse::<f32>() {
                Ok(f) if f.is_finite() => Ok(Value::Float32(f)),
                _ => wrong(&expected::float("Float32")),
            },
            (Ty::Prim(Prim::Decimal), Tree::Number(text)) if json::exponent_fits(text) => {
                match kavach_runtime_core::AnyDecimal::parse(text) {
                    Some(d) => Ok(crate::bigint::decimal_value(d)),
                    None => wrong(expected::NUMBER),
                }
            }
            // A `Decimal` or `BigInt` written as text, as `big_as_text`
            // writes it (decision 0132).
            (Ty::Prim(Prim::Decimal | Prim::BigInt), Tree::Text(text)) if json::is_number(text) => {
                self.decode(&Tree::Number(text.clone()), ty, path)
            }
            (Ty::Prim(Prim::Float | Prim::Float32 | Prim::Decimal), _) => wrong(expected::NUMBER),
            // Any whole number, of any size.
            (Ty::Prim(Prim::BigInt), Tree::Int(n)) => Ok(Value::BigInt(Rc::new(
                kavach_runtime_core::BigInt::from(*n),
            ))),
            (Ty::Prim(Prim::BigInt), Tree::Number(text)) => match text.parse() {
                Ok(n) => Ok(Value::BigInt(Rc::new(n))),
                Err(_) => wrong(expected::WHOLE),
            },
            (Ty::Prim(Prim::BigInt), _) => wrong(expected::WHOLE),
            // Wider than 64 bits (spec 2.1).
            (Ty::Prim(p), _) if p.is_wide() => match crate::wide::from_tree(t, *p) {
                Some(v) => Ok(v),
                None => wrong(&expected::integer(p.name())),
            },
            (Ty::Prim(p), Tree::Int(n)) if p.is_int() => match crate::ops::fits(*n as i128, *p) {
                Some(n) => Ok(Value::Int(n, *p)),
                None => wrong(&expected::integer(p.name())),
            },
            // A `Json` value's number, by its digits (`json.decode_value`).
            (Ty::Prim(p), Tree::Number(text)) if p.is_int() => {
                match text
                    .parse::<i128>()
                    .ok()
                    .and_then(|n| crate::ops::fits(n, *p))
                {
                    Some(n) => Ok(Value::Int(n, *p)),
                    None => wrong(&expected::integer(p.name())),
                }
            }
            (Ty::Prim(p), _) if p.is_int() => wrong(&expected::integer(p.name())),
            (Ty::Optional(_), Tree::Null) => Ok(Value::None),
            (Ty::Optional(x), _) => self.decode(t, x, path),
            (Ty::List(x) | Ty::Set(x), Tree::Array(items)) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(self.decode(item, x, &path_item(path, i))?);
                }
                if matches!(ty, Ty::List(_)) {
                    return Ok(Value::List(Rc::new(out.into())));
                }
                let mut set = MapValue::default();
                for v in out {
                    set.insert(v, Value::Unit);
                }
                Ok(Value::Set(Rc::new(set)))
            }
            (Ty::Tuple(ts), Tree::Array(items)) if ts.len() == items.len() => {
                let mut out = Vec::with_capacity(items.len());
                for (i, (item, t)) in items.iter().zip(ts).enumerate() {
                    out.push(self.decode(item, t, &path_item(path, i))?);
                }
                Ok(Value::Tuple(out))
            }
            (Ty::Tuple(ts), _) => wrong(&expected::items(ts.len())),
            (Ty::List(_) | Ty::Set(_), _) => wrong(expected::ARRAY),
            (Ty::Map(key, v), Tree::Object(fields)) => {
                let mut map = MapValue::default();
                for (k, value) in fields {
                    let at = path_field(path, k);
                    // A key is text, read back as the key type (0132).
                    let kind = match &**key {
                        Ty::Prim(Prim::String | Prim::Char) => json::KeyKind::Text,
                        Ty::Prim(_) => json::KeyKind::Scalar,
                        // Keyed by the value a variant carries (2.6).
                        Ty::Adt(def, _) => match self.first_carried(*def) {
                            Some(VariantValue::Int(_)) => json::KeyKind::Scalar,
                            Some(VariantValue::Text(_)) => json::KeyKind::Text,
                            None => json::KeyKind::Other,
                        },
                        _ => json::KeyKind::Other,
                    };
                    let key = self.decode(&json::key_tree(k, kind), key, &at)?;
                    let value = self.decode(value, v, &at)?;
                    map.insert(key, value);
                }
                Ok(Value::Map(Rc::new(map)))
            }
            (Ty::Map(..), _) => wrong(expected::OBJECT),
            (Ty::Adt(def, _), _) if crate::json::is_json(*def) => Ok(self.json_value(t.clone())),
            (Ty::Adt(def, args), _) => self.decode_type(t, *def, args, path),
            (Ty::Union(members), _) => self.decode_member(t, members, path),
            _ => wrong(expected::OBJECT),
        }
    }

    /// A record or union value of type `def`.
    fn decode_type(&mut self, t: &Tree, def: usize, args: &[Ty], path: &str) -> Decoded<'a> {
        let name: Rc<str> = Rc::from(self.c.resolution.defs[def].name.as_str());
        // `Box<Yes>`: its fields' `T` is `Yes` (spec 2.12).
        let params = self.type_params(def, args);
        // A distinct type is read as the value it holds (spec 2.21).
        if self.distinct_def(def)
            && let Some(held) = self.field_ty(def, "value")
        {
            return self.decode(t, &held, path);
        }
        if let Some(decl) = self.records.get(&def).copied() {
            if let TypeBody::Record(r) = &decl.body
                && let Some(kind) = Kind::of(&name, r.fields.iter().map(|f| &*f.name.name))
            {
                return self.decode_date(t, kind, def, path);
            }
            let (Tree::Object(given), TypeBody::Record(r)) = (t, &decl.body) else {
                return self.problem(path, expected::OBJECT);
            };
            let fields = self.decode_fields(given, &r.fields, def, &params, path)?;
            return Ok(Value::Record {
                def,
                name,
                fields,
                life: None,
            });
        }
        let Some(TypeBody::Union(variants)) = self.unions.get(&def).map(|d| &d.body) else {
            return self.problem(path, expected::OBJECT);
        };
        // By the value variants carry, when they do (spec 2.6).
        let carry = variants.iter().any(|x| x.value.is_some());
        let found = match t {
            _ if carry => variants
                .iter()
                .find(|x| x.value.as_ref().is_some_and(|v| is_carried(t, v)))
                .map(|x| (x, Vec::new())),
            Tree::Text(v) => variants
                .iter()
                .find(|x| x.name.name == *v && x.fields.is_empty())
                .map(|x| (x, Vec::new())),
            Tree::Object(one) if one.len() == 1 => {
                let (v, inner) = &one[0];
                match (variants.iter().find(|x| x.name.name == *v), inner) {
                    (Some(x), Tree::Object(given)) => Some((x, given.clone())),
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((variant, given)) = found else {
            return self.problem(path, &expected::variant(&name));
        };
        let at = path_field(path, &variant.name.name);
        let owner = self
            .decl
            .get(&variant.name.span.start)
            .copied()
            .unwrap_or(def);
        let fields = self.decode_fields(&given, &variant.fields, owner, &params, &at)?;
        let name = Rc::from(variant.name.name.as_str());
        let life = self.variant_life(def, &name, &fields);
        Ok(Value::Variant {
            union: def,
            name,
            fields,
            life,
        })
    }

    /// A `std.time` `Date`, `Time` or `DateTime` (record `def`) from its
    /// ISO 8601 text (spec 2.12).
    fn decode_date(&mut self, t: &Tree, kind: Kind, def: usize, path: &str) -> Decoded<'a> {
        let numbers = match t {
            Tree::Text(s) => dates::read(kind, s),
            _ => None,
        };
        let Some(n) = numbers else {
            return self.problem(path, kind.expected());
        };
        Ok(self.date_value(kind, def, &n))
    }

    /// Record `def` of `kind` holding numbers `n` in order.
    fn date_value(&self, kind: Kind, def: usize, n: &[i64]) -> Value<'a> {
        let int = |v: i64| Value::Int(i128::from(v), Prim::Int);
        let names: &[&str] = match kind {
            Kind::Date => &["year", "month", "day"],
            Kind::Time => &["hour", "minute", "second", "ms"],
            Kind::DateTime => &["date", "time"],
        };
        let part = |name: &str, kind: Kind, n: &[i64]| match self.field_ty(def, name) {
            Some(Ty::Adt(d, _)) => self.date_value(kind, d, n),
            _ => Value::Unit,
        };
        let values: Vec<Value<'a>> = match kind {
            Kind::DateTime => vec![
                part("date", Kind::Date, &n[..3]),
                part("time", Kind::Time, &n[3..]),
            ],
            _ => n.iter().map(|v| int(*v)).collect(),
        };
        Value::Record {
            def,
            name: Rc::from(self.c.resolution.defs[def].name.as_str()),
            fields: names
                .iter()
                .zip(values)
                .map(|(name, value)| Field {
                    name: Rc::from(*name),
                    value,
                    secret: false,
                })
                .collect(),
            life: None,
        }
    }

    /// The fields of a record or variant: each from `given`, or its
    /// default, or `none` when it is optional.
    fn decode_fields(
        &mut self,
        given: &[(String, Tree)],
        declared: &'a [kavach_ast::Field],
        owner: usize,
        params: &HashMap<DefId, Ty>,
        path: &str,
    ) -> Result<Vec<Field<'a>>, Flow<'a>> {
        let mut out = Vec::with_capacity(declared.len());
        // A field the type doesn't have (decision 0096).
        if !IGNORE.with(std::cell::Cell::get) {
            for (k, _) in given {
                if !declared.iter().any(|f| f.name.name == *k) {
                    self.problem(&path_field(path, k), expected::NO_FIELD)?;
                }
            }
        }
        for f in declared {
            let name = f.name.name.as_str();
            let ty = self.field_ty(owner, name).map(|t| subst(&t, params));
            let at = path_field(path, name);
            let value = match (given.iter().find(|(k, _)| k == name), &f.default, &ty) {
                (Some((_, t)), _, Some(ty)) => self.decode(t, ty, &at)?,
                (None, Some(d), _) => self.eval(d)?,
                (None, None, Some(Ty::Optional(_))) => Value::None,
                _ => self.problem(path, &expected::field(name))?,
            };
            out.push(Field {
                name: Rc::from(name),
                value,
                secret: f.is_secret,
            });
        }
        Ok(out)
    }

    /// The checked type of field `name` of record or union `def`.
    pub(crate) fn field_ty(&self, def: usize, name: &str) -> Option<Ty> {
        self.c.field_types.get(&(def, name.to_string())).cloned()
    }
}
