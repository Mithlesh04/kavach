// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The JSON Schema of a type (`json.schema<T>()`, spec 2.12), built from
//! it, with the doc comments of types and fields as descriptions; and the
//! one `ask<T>` sends the model (spec 8.4, `ask`).

use crate::Compiled;
use kavach_ast::{Field, ItemKind, TypeBody, TypeDecl, VariantValue};
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefId;
use kavach_runtime_core::json::Tree;
use kavach_runtime_core::json::dates::Kind;

mod ask;
pub use ask::{NO_SCHEMA, answer_text, ask_request, ask_schema};
#[cfg(test)]
mod tests;

/// The JSON Schema of `t` (`json.schema<T>()`, spec 2.12), or `None`
/// for a type with none (maps, tuples, functions).
pub fn json_schema(c: &Compiled, t: &Ty) -> Option<Tree> {
    Schemas::new(c).schema(t)
}

/// As `json_schema`, asked for by the code at `at`. The standard library
/// reads its own types' schemas, so there a `BigInt` has one: a
/// `std.table` row may hold a number of any size.
pub fn json_schema_at(c: &Compiled, t: &Ty, at: u32) -> Option<Tree> {
    let module = &c.resolution.modules[c.resolution.module_at(at)];
    Schemas {
        big: module.name.starts_with("std."),
        ..Schemas::new(c)
    }
    .schema(t)
}

/// The description of the function `arg` names, for `json.describe`
/// (spec 2.12): its name, doc comment, parameters with their schemas, the
/// schemas of its result and error, its `uses` and its examples as text.
pub fn describe_fn(c: &Compiled, arg: &kavach_ast::Expr) -> Option<Tree> {
    let kavach_ast::ExprKind::Name(id) = &arg.kind else {
        return None;
    };
    let def = *c.resolution.uses.get(&id.span.start)?;
    let ty = c.expr_types.get(&arg.type_key())?;
    describe(c, def, ty, false)
}

/// The description of function `def` as a value, for `json.describe` on
/// a function value (spec 2.12): `None` for a generic function.
pub fn describe_def(c: &Compiled, def: kavach_resolver::DefId) -> Option<Tree> {
    let span = c.resolution.defs[def].span?;
    describe(c, def, c.expr_types.get(&(span.start, span.end))?, true)
}

/// `any`: a part with no schema (a function, a built-in `Error`) is `{}`,
/// any value, as a function value's description has it; otherwise the
/// description fails, which is a compile error for a named function.
fn describe(c: &Compiled, def: kavach_resolver::DefId, ty: &Ty, any: bool) -> Option<Tree> {
    let Ty::Fn(params, ret, _) = ty else {
        return None;
    };
    let schema = |t: &Ty| match (Schemas::new(c)).schema(t) {
        None if any => Some(Tree::Object(Vec::new())),
        found => found,
    };
    let span = c.resolution.defs[def].span?;
    let (docs, f) = c.file.items.iter().find_map(|item| match &item.kind {
        ItemKind::Fn(f) if f.name.span == span => Some((&item.docs, f)),
        _ => None,
    })?;
    let mut described = Vec::new();
    for (p, t) in f.params.iter().zip(params) {
        described.push(Tree::Object(vec![
            ("name".into(), text(&p.name.name)),
            ("schema".into(), schema(t)?),
        ]));
    }
    let (ok, err) = match &**ret {
        Ty::Result(ok, err) => (&**ok, Some(schema(err)?)),
        ok => (ok, None),
    };
    let result = match ok {
        Ty::Unit => kind("null"),
        t => schema(t)?,
    };
    let uses = c.uses.get(&def).cloned().unwrap_or_default();
    let examples = f.examples.iter().map(|x| {
        let end = x.fails.as_ref().map_or(x.expr.span.end, |e| e.span.end);
        text(&c.src[x.expr.span.start as usize..end as usize])
    });
    Some(Tree::Object(vec![
        ("name".into(), text(&f.name.name)),
        ("doc".into(), text(&docs.join(" "))),
        ("params".into(), Tree::Array(described)),
        ("result".into(), result),
        ("error".into(), err.unwrap_or(Tree::Null)),
        (
            "capabilities".into(),
            Tree::Array(uses.iter().map(|u| text(u)).collect()),
        ),
        ("examples".into(), Tree::Array(examples.collect())),
    ]))
}

fn text(s: &str) -> Tree {
    Tree::Text(s.to_string())
}

fn kind(k: &str) -> Tree {
    Tree::Object(vec![("type".into(), text(k))])
}

struct Schemas<'c> {
    c: &'c Compiled,
    /// What each type parameter of the generic records being described
    /// stands for: `T` is `Item` inside `Page<Item>`.
    args: std::cell::RefCell<std::collections::HashMap<DefId, Ty>>,
    /// For `ask` (spec 8.4): dicts and tuples in their wire shape.
    ask: bool,
    /// Whether a `BigInt` has a schema (`json_schema_at`).
    big: bool,
    /// The records and unions being described, with their type
    /// arguments: one met again inside itself has no schema.
    open: std::cell::RefCell<Vec<(DefId, Vec<Ty>)>>,
    /// The variants kept by `DbError without NotFound` (spec 2.24), for
    /// the union's schema being made next.
    kept: std::cell::RefCell<Option<Vec<String>>>,
}

impl<'c> Schemas<'c> {
    fn new(c: &'c Compiled) -> Self {
        Schemas {
            c,
            args: Default::default(),
            ask: false,
            big: false,
            open: Default::default(),
            kept: Default::default(),
        }
    }

    /// `t` with each type parameter replaced by what it stands for.
    fn apply(&self, t: &Ty) -> Ty {
        let one = |t: &Ty| Box::new(self.apply(t));
        match t {
            Ty::Param(d) => self.args.borrow().get(d).cloned().unwrap_or(Ty::Param(*d)),
            Ty::List(x) => Ty::List(one(x)),
            Ty::Set(x) => Ty::Set(one(x)),
            Ty::Optional(x) => Ty::Optional(one(x)),
            Ty::Map(k, v) => Ty::Map(one(k), one(v)),
            Ty::Tuple(xs) => Ty::Tuple(xs.iter().map(|x| self.apply(x)).collect()),
            Ty::Adt(d, xs) => Ty::Adt(*d, xs.iter().map(|x| self.apply(x)).collect()),
            Ty::Anon(fs, m) => Ty::Anon(
                fs.iter().map(|(n, x)| (n.clone(), self.apply(x))).collect(),
                m.clone(),
            ),
            other => other.clone(),
        }
    }

    /// Record or union `def` with type arguments `args` (`Page<Item>`);
    /// `None` for one that holds itself, whose schema would never end
    /// (spec 2.12). The checker refuses such a written `T`; this guards
    /// what a type parameter stands for, and the limit of 64 levels an
    /// instance that grows each time (`W<[T]>` inside `W<T>`).
    fn instance_schema(&self, def: DefId, args: &[Ty]) -> Option<Tree> {
        let args: Vec<Ty> = args.iter().map(|a| self.apply(a)).collect();
        let here = (def, args.clone());
        let open = self.open.borrow().len();
        if open >= 64 || self.open.borrow().contains(&here) {
            return None;
        }
        let params: Vec<DefId> = self
            .decl(def)?
            .generics
            .iter()
            .filter_map(|g| {
                let defs = &self.c.resolution.defs;
                defs.iter().position(|d| d.span == Some(g.name.span))
            })
            .collect();
        let saved = self.args.borrow().clone();
        self.args.borrow_mut().extend(params.into_iter().zip(args));
        self.open.borrow_mut().push(here);
        let made = self.type_schema(def);
        self.open.borrow_mut().pop();
        *self.args.borrow_mut() = saved;
        made
    }

    /// The declaration of record or union `def`.
    fn decl(&self, def: DefId) -> Option<&'c TypeDecl> {
        self.item(def).map(|(_, t)| t)
    }

    /// The declaration of record or union `def`, with its doc comment.
    fn item(&self, def: DefId) -> Option<(&'c [String], &'c TypeDecl)> {
        let span = self.c.resolution.defs[def].span?;
        self.c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Type(t) if t.name.span == span => Some((&item.docs[..], t)),
            _ => None,
        })
    }

    fn schema(&self, t: &Ty) -> Option<Tree> {
        Some(match t {
            Ty::Prim(Prim::Bool) => kind("boolean"),
            Ty::Prim(Prim::String | Prim::Char) => kind("string"),
            // Base64 text (spec 2.12).
            Ty::Prim(Prim::Bytes) => Tree::Object(vec![
                ("type".into(), text("string")),
                ("contentEncoding".into(), text("base64")),
            ]),
            Ty::Prim(Prim::Float | Prim::Float32 | Prim::Decimal | Prim::Places(..)) => {
                kind("number")
            }
            // An unsigned one can't be negative, which Protocol Buffers
            // needs to know to read a `UInt64` (14.14).
            Ty::Prim(Prim::UInt8 | Prim::UInt16 | Prim::UInt32 | Prim::UInt64) => {
                Tree::Object(vec![
                    ("type".into(), text("integer")),
                    ("minimum".into(), Tree::Int(0)),
                ])
            }
            Ty::Prim(Prim::BigInt) if self.big => Tree::Object(vec![
                ("type".into(), text("integer")),
                ("x-any-size".into(), Tree::Bool(true)),
            ]),
            Ty::Prim(p) if p.is_int() => kind("integer"),
            // A limit isn't in a schema, and a frozen value is its `T`.
            Ty::Sized(held, ..) | Ty::Frozen(held, _, None) => self.schema(held)?,
            Ty::Optional(inner) => Tree::Object(vec![(
                "anyOf".into(),
                Tree::Array(vec![self.schema(inner)?, kind("null")]),
            )]),
            Ty::List(item) => Tree::Object(vec![
                ("type".into(), text("array")),
                ("items".into(), self.schema(item)?),
            ]),
            // In `ask`, a dict is a list of key-value records and a tuple
            // a record with its positions as names, each marked for
            // `ask::wire_shape` (spec 8.4).
            Ty::Map(k, v) if self.ask => {
                let entry = closed(
                    vec![
                        ("key".into(), self.schema(k)?),
                        ("value".into(), self.schema(v)?),
                    ],
                    vec![text("key"), text("value")],
                );
                Tree::Object(vec![
                    ("type".into(), text("array")),
                    ("items".into(), entry),
                    (ask::WIRE.into(), text("dict")),
                ])
            }
            Ty::Tuple(xs) if self.ask => {
                let mut properties = Vec::new();
                for (i, x) in xs.iter().enumerate() {
                    properties.push((i.to_string(), self.schema(x)?));
                }
                let required = (0..xs.len()).map(|i| text(&i.to_string())).collect();
                let Tree::Object(mut parts) = closed(properties, required) else {
                    return None;
                };
                parts.push((ask::WIRE.into(), text("tuple")));
                Tree::Object(parts)
            }
            // A map with text keys: an open object (spec 2.12).
            Ty::Map(k, v) if **k == Ty::Prim(Prim::String) => Tree::Object(vec![
                ("type".into(), text("object")),
                ("additionalProperties".into(), self.schema(v)?),
            ]),
            // A `Json` value is any JSON value (spec 2.12).
            Ty::Adt(def, _) if self.c.resolution.std_type("Json") == Some(*def) => {
                Tree::Object(Vec::new())
            }
            Ty::Adt(def, args) => self.instance_schema(*def, args)?,
            // Only the variants kept (spec 2.24).
            Ty::Variants(base, kept, _) => {
                *self.kept.borrow_mut() = Some(kept.clone());
                let s = self.schema(base);
                self.kept.borrow_mut().take();
                s?
            }
            // An anonymous record (spec 2.14): an object with its fields,
            // in the order they are shown.
            // A `partial` one's fields allow `null` only when they can be
            // cleared, and none is required (spec 2.24).
            Ty::Anon(fs, made) => {
                let mut properties = Vec::new();
                let mut required = Vec::new();
                let mut fs: Vec<&(String, Ty)> = fs.iter().collect();
                self.c.made.sort_fields(&mut fs, |f| &f.0);
                // A `secret` field, as in a declared record below.
                let hidden = |own: &str, mut s: Tree| {
                    if made.is_secret(own)
                        && let Tree::Object(parts) = &mut s
                    {
                        parts.push(("writeOnly".into(), Tree::Bool(true)));
                    }
                    s
                };
                for (own, ty) in fs {
                    // By its name in JSON (spec 2.12, *JSON names*).
                    let names = made.json_names(own);
                    let name = names.first().unwrap_or(own);
                    let ty = match self.apply(ty) {
                        Ty::Optional(inner) if made.is_partial() && !made.can_clear(own) => {
                            let s = self.named(hidden(own, self.schema(&inner)?), names);
                            properties.push((name.to_string(), s));
                            continue;
                        }
                        ty => ty,
                    };
                    let s = self.named(hidden(own, self.schema(&ty)?), names);
                    properties.push((name.to_string(), s));
                    if !matches!(ty, Ty::Optional(_)) {
                        required.push(text(name));
                    }
                }
                closed(properties, required)
            }
            // A generic record's field: what `T` stands for here.
            Ty::Param(_) => match self.apply(t) {
                Ty::Param(_) => return None,
                known => self.schema(&known)?,
            },
            _ => return None,
        })
    }

    /// A record or union's schema, with its doc comment as the
    /// description.
    fn type_schema(&self, def: DefId) -> Option<Tree> {
        let (docs, decl) = self.item(def)?;
        let mut s = self.shape_schema(def, decl)?;
        if !docs.is_empty()
            && let Tree::Object(parts) = &mut s
        {
            parts.push(("description".into(), text(&docs.join(" "))));
        }
        Some(s)
    }

    /// A record: an object with its fields; a union: one of its variants,
    /// as JSON writes them (spec 2.12): a name, or `{"Name": {fields}}`.
    fn shape_schema(&self, def: DefId, decl: &TypeDecl) -> Option<Tree> {
        let kept = self.kept.borrow_mut().take();
        let vs = match &decl.body {
            // A distinct type is the value it holds (spec 2.21).
            TypeBody::Record(r) if r.distinct => {
                let held = self.c.field_types.get(&(def, "value".to_string()))?;
                return self.schema(held);
            }
            // `std.time`'s types are ISO 8601 text in JSON.
            TypeBody::Record(r) => {
                let names = r.fields.iter().map(|f| f.name.name.as_str());
                if let Some(kind) = Kind::of(&decl.name.name, names) {
                    let (key, value) = kind.schema();
                    return Some(Tree::Object(vec![
                        ("type".into(), text("string")),
                        (key.into(), text(value)),
                    ]));
                }
                return self.object(def, &r.fields);
            }
            TypeBody::Union(vs) => (vs.iter())
                .filter(|v| kept.as_ref().is_none_or(|k| k.contains(&v.name.name)))
                .collect::<Vec<_>>(),
            // An alias names an anonymous shape; `ask<T>` and JSON take
            // declared types (spec 2.14).
            TypeBody::Alias(_) => return None,
        };
        // A variant without fields is its name, or the value it carries
        // (spec 2.6): text, or a whole number.
        let mut kind = "string";
        let plain: Vec<Tree> = vs
            .iter()
            .filter(|v| v.fields.is_empty())
            .map(|v| match &v.value {
                Some(VariantValue::Int(n)) => {
                    kind = "integer";
                    i64::try_from(*n).map_or(Tree::Number(n.to_string()), Tree::Int)
                }
                Some(VariantValue::Text(t)) => text(t),
                None => text(&v.name.name),
            })
            .collect();
        let mut options = Vec::new();
        if !plain.is_empty() {
            options.push(Tree::Object(vec![
                ("type".into(), text(kind)),
                ("enum".into(), Tree::Array(plain)),
            ]));
        }
        for v in vs.iter().filter(|v| !v.fields.is_empty()) {
            let vdef = self
                .c
                .resolution
                .defs
                .iter()
                .position(|d| d.span == Some(v.name.span))?;
            let inner = self.object(vdef, &v.fields)?;
            options.push(closed(
                vec![(v.name.name.clone(), inner)],
                vec![text(&v.name.name)],
            ));
        }
        Some(Tree::Object(vec![("anyOf".into(), Tree::Array(options))]))
    }

    /// An object with `fields` (of record or variant `def`); doc comments
    /// become descriptions.
    fn object(&self, def: DefId, fields: &[Field]) -> Option<Tree> {
        let mut properties = Vec::new();
        let mut required = Vec::new();
        for f in fields {
            let name = f.json_name().to_string();
            let ty = self.c.field_types.get(&(def, f.name.name.clone()))?;
            let mut s = self.schema(ty)?;
            if !f.docs.is_empty()
                && let Tree::Object(parts) = &mut s
            {
                add_description(parts, &f.docs.join(" "));
            }
            // A `secret` field is taken in but never written out (spec
            // 2.11): JSON Schema's own word for that.
            if f.is_secret
                && let Tree::Object(parts) = &mut s
            {
                parts.push(("writeOnly".into(), Tree::Bool(true)));
            }
            if f.default.is_none() && !matches!(ty, Ty::Optional(_)) {
                required.push(text(&name));
            }
            properties.push((name, self.named(s, &f.json)));
        }
        Some(closed(properties, required))
    }

    /// Schema `s` of a field with the JSON names `names`: noted in it when
    /// they are several, which `ask` leaves out (decision 0306).
    fn named<S: AsRef<str>>(&self, mut s: Tree, names: &[S]) -> Tree {
        if names.len() > 1
            && !self.ask
            && let Tree::Object(parts) = &mut s
        {
            let names = names.iter().map(|n| text(n.as_ref())).collect();
            parts.push(("x-names".into(), Tree::Array(names)));
        }
        s
    }
}

/// An object schema with these properties and no others.
fn closed(properties: Vec<(String, Tree)>, required: Vec<Tree>) -> Tree {
    Tree::Object(vec![
        ("type".into(), text("object")),
        ("properties".into(), Tree::Object(properties)),
        ("required".into(), Tree::Array(required)),
        ("additionalProperties".into(), Tree::Bool(false)),
    ])
}

/// Gives `parts` the description `doc`, a field's: before the one its
/// type already has (a union's doc), in one `description`, since a JSON
/// object can't name a key twice (N6: native code refused such a schema).
fn add_description(parts: &mut Vec<(String, Tree)>, doc: &str) {
    match parts.iter_mut().find(|(k, _)| k == "description") {
        Some((_, Tree::Text(old))) if old != doc => *old = format!("{doc} {old}"),
        Some(_) => {}
        None => parts.push(("description".into(), text(doc))),
    }
}
