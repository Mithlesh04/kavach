// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generated values (spec 11.3): edge cases first, then random ones.

use crate::interp::Interp;
use crate::map::MapValue;
use crate::ops::int_range;
use crate::value::{Field, Value};
use kavach_ast::{Span, TypeBody, TypeExpr, TypeKind};
use kavach_checker::Prim;
use kavach_resolver::{DefId, DefKind};
use std::rc::Rc;

pub(crate) use super::rng::Rng;

/// A type that values can be generated for.
#[derive(Clone, Debug)]
pub(crate) enum Gen {
    Int(Prim),
    Float,
    /// A `Float32`: a float, not a whole number of that type.
    Float32,
    /// `Decimal`, or a `Decimal<digits: d, places: p>` (spec 2.1).
    Decimal(Prim),
    Bool,
    Char,
    Str,
    /// Raw data (spec 2.13).
    Bytes,
    List(Box<Gen>),
    Map(Box<Gen>, Box<Gen>),
    Optional(Box<Gen>),
    Tuple(Vec<Gen>),
    /// A record or union declared in the file.
    Adt(DefId),
}

/// How a value is chosen: the `n`th edge case, or at random.
#[derive(Clone, Copy)]
pub(crate) enum Pick {
    Edge(usize),
    Random,
}

/// Deeper than this, lists are empty and optionals `none`, so recursive
/// types stay small.
const MAX_DEPTH: usize = 3;

const TEXTS: [&str; 6] = ["", "a", " ", "สวัสดี", "Hello, World!", "0"];

impl<'a> Interp<'a> {
    /// The generator for a written type, or `None` if values of it can't
    /// be generated yet (functions, generics, capabilities).
    /// Whether type `def` is a tag's (spec 10.15), so only its literals
    /// make one.
    fn made_by_literals(&self, def: kavach_resolver::DefId) -> bool {
        self.c.file.items.iter().any(|item| match &item.kind {
            kavach_ast::ItemKind::Literal(l) => match &l.ty.kind {
                TypeKind::Named { path, .. } => {
                    self.c.resolution.uses.get(&path.segments[0].span.start) == Some(&def)
                }
                _ => false,
            },
            _ => false,
        })
    }

    pub(crate) fn gen_of(&self, t: &TypeExpr) -> Option<Gen> {
        // `UInt<bits: 12>`, `Int<range: 1..=65535>`,
        // `Decimal<digits: 6, places: 2>` (spec 2.1).
        if let Some(p) = self.c.numbers.wholes.get(&(t.span.start, t.span.end)) {
            return Some(match p.is_decimal() {
                true => Gen::Decimal(*p),
                false => Gen::Int(*p),
            });
        }
        Some(match &t.kind {
            TypeKind::Named { path, args } => {
                let first = &path.segments[0];
                let def = *self.c.resolution.uses.get(&first.span.start)?;
                match self.c.resolution.defs[def].kind {
                    // A tag's type comes only from its literals (10.15).
                    DefKind::Type if args.is_empty() && self.made_by_literals(def) => return None,
                    DefKind::Type if args.is_empty() => Gen::Adt(def),
                    DefKind::Builtin => match (first.name.as_str(), args.as_slice()) {
                        ("String", []) => Gen::Str,
                        ("Bytes", []) => Gen::Bytes,
                        ("Float", []) => Gen::Float,
                        ("Float32", []) => Gen::Float32,
                        ("Decimal", []) => Gen::Decimal(Prim::Decimal),
                        ("Bool", []) => Gen::Bool,
                        ("Char", []) => Gen::Char,
                        ("List", [t]) => Gen::List(Box::new(self.gen_of(t)?)),
                        ("Dict", [k, v]) => {
                            Gen::Map(Box::new(self.gen_of(k)?), Box::new(self.gen_of(v)?))
                        }
                        (name, []) => match Prim::from_name(name)? {
                            p if crate::ops::fits(0, p).is_some() && p != Prim::Decimal => {
                                Gen::Int(p)
                            }
                            _ => return None,
                        },
                        _ => return None,
                    },
                    // A type parameter, filled with a built-in type (11.2).
                    DefKind::GenericParam => super::fill::gen_for(self.filled.get(&def)?)?,
                    _ => return None,
                }
            }
            TypeKind::List(t) => Gen::List(Box::new(self.gen_of(t)?)),
            TypeKind::Optional(t) => Gen::Optional(Box::new(self.gen_of(t)?)),
            TypeKind::Map(k, v) => Gen::Map(Box::new(self.gen_of(k)?), Box::new(self.gen_of(v)?)),
            TypeKind::Tuple(ts) => {
                Gen::Tuple(ts.iter().map(|t| self.gen_of(t)).collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    /// The arguments of call number `k` of `t` (spec 11.3): the values
    /// always tried first, then random ones. Of those, each argument is
    /// one of the first again a time in four, on its own: a 0 then meets
    /// many values of the other arguments, not one.
    pub(super) fn arguments(
        &mut self,
        t: &super::targets::Target<'a>,
        k: usize,
        rng: &mut Rng,
    ) -> Option<Vec<Value<'a>>> {
        (t.params.iter().enumerate())
            .map(|(n, g)| {
                let pick = match k {
                    ..40 => Pick::Edge(k + n * 3),
                    _ if t.params.len() > 1 && rng.below(4) == 0 => Pick::Edge(rng.below(1 << 16)),
                    _ => Pick::Random,
                };
                self.generate(g, pick, &t.near, rng, 0)
            })
            .collect()
    }

    /// A value of `g`, or `None` when no valid one was found (a record
    /// whose invariant every try broke).
    pub(crate) fn generate(
        &mut self,
        g: &Gen,
        pick: Pick,
        near: &[i128],
        rng: &mut Rng,
        depth: usize,
    ) -> Option<Value<'a>> {
        let edge = |n: usize| match pick {
            Pick::Edge(i) => Some(i % n.max(1)),
            Pick::Random => None,
        };
        Some(match g {
            Gen::Int(p) if p.is_wide() => {
                let at = match pick {
                    Pick::Edge(i) => Some(i),
                    Pick::Random => None,
                };
                crate::wide::generate(*p, at, near, rng)
            }
            Gen::Int(p) => {
                let (lo, hi) = int_range(*p);
                let mut edges = vec![0, 1, -1, lo, hi];
                edges.extend(near.iter().flat_map(|n| [n - 1, *n, n.saturating_add(1)]));
                edges.retain(|n| (lo..=hi).contains(n));
                let n = match edge(edges.len()) {
                    Some(i) => edges[i],
                    // Small values most often; a range far from 0 has none.
                    // The middle ones up to 1,000, 10,000, 100,000 or a
                    // million, as often each: every size is tried, and a
                    // count of a million rounds isn't the usual case.
                    None => match rng.below(10) {
                        0..=4 if lo <= 100 && hi >= -100 => rng.range(lo.max(-100), hi.min(100)),
                        5..=7 if lo <= 1_000_000 && hi >= -1_000_000 => {
                            let most = 10_i128.pow(3 + rng.below(4) as u32).max(lo).max(-hi);
                            rng.range(lo.max(-most), hi.min(most))
                        }
                        _ => rng.range(lo, hi),
                    },
                };
                // A `BigInt` is a value of its own, as its literals are.
                match p {
                    Prim::BigInt => Value::BigInt(Rc::new(n.into())),
                    p => Value::Int(n, *p),
                }
            }
            Gen::Float => {
                const EDGES: [f64; 6] = [0.0, 1.0, -1.0, 0.5, 1e300, -1e-300];
                Value::Float(match edge(EDGES.len()) {
                    Some(i) => EDGES[i],
                    None => rng.range(-1_000_000, 1_000_000) as f64 / 100.0,
                })
            }
            Gen::Float32 => {
                const EDGES: [f32; 6] = [0.0, 1.0, -1.0, 0.5, 1e30, -1e-30];
                Value::Float32(match edge(EDGES.len()) {
                    Some(i) => EDGES[i],
                    None => (rng.range(-1_000_000, 1_000_000) as f64 / 100.0) as f32,
                })
            }
            Gen::Decimal(p) => {
                let at = match pick {
                    Pick::Edge(i) => Some(i),
                    Pick::Random => None,
                };
                super::decimals::generate(*p, at, near, rng)
            }
            Gen::Bool => Value::Bool(match edge(2) {
                Some(i) => i == 1,
                None => rng.below(2) == 1,
            }),
            Gen::Char => {
                const EDGES: [char; 4] = ['a', ' ', '0', '日'];
                Value::Char(match edge(EDGES.len()) {
                    Some(i) => EDGES[i],
                    None => (b'a' + rng.below(26) as u8) as char,
                })
            }
            Gen::Str => {
                let text = match edge(TEXTS.len() + 1) {
                    Some(i) if i < TEXTS.len() => TEXTS[i].to_string(),
                    Some(_) => "x".repeat(1_000),
                    None => {
                        let len = rng.below(12);
                        (0..len)
                            .map(|_| match rng.below(10) {
                                0 => ' ',
                                1 => (b'0' + rng.below(10) as u8) as char,
                                2 => 'é',
                                _ => (b'a' + rng.below(26) as u8) as char,
                            })
                            .collect()
                    }
                };
                self.str_value(&text)
            }
            Gen::Bytes => {
                const EDGES: [&[u8]; 3] = [b"", &[13, 10, 13, 10], &[0]];
                let data = match edge(EDGES.len()) {
                    Some(i) => EDGES[i].to_vec(),
                    None => (0..rng.below(16)).map(|_| rng.below(256) as u8).collect(),
                };
                Value::Bytes(data.into())
            }
            Gen::Optional(inner) => {
                let none = match pick {
                    Pick::Edge(i) => i % 2 == 0,
                    Pick::Random => rng.below(3) == 0,
                };
                if none || depth >= MAX_DEPTH {
                    Value::None
                } else {
                    self.generate(inner, pick, near, rng, depth + 1)?
                }
            }
            Gen::List(item) => {
                let len = match pick {
                    _ if depth >= MAX_DEPTH => 0,
                    Pick::Edge(i) => [0, 1, 4, 2][i % 4],
                    Pick::Random => rng.below(8),
                };
                let mut items = Vec::new();
                for k in 0..len {
                    let p = match pick {
                        Pick::Edge(i) => Pick::Edge(i / 4 + k),
                        Pick::Random => Pick::Random,
                    };
                    items.push(self.generate(item, p, near, rng, depth + 1)?);
                }
                // The fourth edge case is a list with a duplicate.
                if matches!(pick, Pick::Edge(i) if i % 4 == 3) && !items.is_empty() {
                    items[1] = items[0].clone();
                }
                Value::List(Rc::new(items.into()))
            }
            Gen::Map(k, v) => {
                let len = match pick {
                    _ if depth >= MAX_DEPTH => 0,
                    Pick::Edge(i) => [0, 1, 3][i % 3],
                    Pick::Random => rng.below(6),
                };
                let mut map = MapValue::default();
                for n in 0..len {
                    let p = match pick {
                        Pick::Edge(i) => Pick::Edge(i / 3 + n),
                        Pick::Random => Pick::Random,
                    };
                    let key = self.generate(k, p, near, rng, depth + 1)?;
                    map.insert(key, self.generate(v, p, near, rng, depth + 1)?);
                }
                Value::Map(Rc::new(map))
            }
            Gen::Tuple(gs) => {
                let mut items = Vec::new();
                for (n, g) in gs.iter().enumerate() {
                    let p = match pick {
                        Pick::Edge(i) => Pick::Edge(i + n),
                        Pick::Random => Pick::Random,
                    };
                    items.push(self.generate(g, p, near, rng, depth + 1)?);
                }
                Value::Tuple(items)
            }
            Gen::Adt(def) => return self.generate_adt(*def, pick, near, rng, depth),
        })
    }

    /// Whether `g` can make any value: a record whose fields all can, a
    /// union with a variant that can, or a type with its own `sample`.
    /// A record holding a `Shared` can't (its field has no generator), nor
    /// a standard library type that holds something open.
    pub(crate) fn generable(&self, g: &Gen, seen: &mut Vec<DefId>) -> bool {
        let def = match g {
            Gen::List(x) | Gen::Optional(x) => return self.generable(x, seen),
            Gen::Map(k, v) => return self.generable(k, seen) && self.generable(v, seen),
            Gen::Tuple(xs) => return xs.iter().all(|x| self.generable(x, seen)),
            Gen::Adt(def) => *def,
            _ => return true,
        };
        // A type met again inside itself is judged where it was met first.
        if seen.contains(&def) || self.sampler(def).is_some() {
            return true;
        }
        if self.holds_open(def) {
            return false;
        }
        let decl = self.records.get(&def).or_else(|| self.unions.get(&def));
        seen.push(def);
        let fields_can = |i: &Self, fields: &[kavach_ast::Field], seen: &mut Vec<DefId>| {
            fields
                .iter()
                .all(|f| i.gen_of(&f.ty).is_some_and(|g| i.generable(&g, seen)))
        };
        let can = match decl.map(|d| &d.body) {
            Some(TypeBody::Record(r)) => fields_can(self, &r.fields, seen),
            Some(TypeBody::Union(vs)) => vs.iter().any(|v| fields_can(self, &v.fields, seen)),
            _ => false,
        };
        seen.pop();
        can
    }

    /// A record (never one that breaks an invariant) or a union variant.
    fn generate_adt(
        &mut self,
        def: DefId,
        pick: Pick,
        near: &[i128],
        rng: &mut Rng,
        depth: usize,
    ) -> Option<Value<'a>> {
        let decl = self
            .records
            .get(&def)
            .or_else(|| self.unions.get(&def))
            .copied()?;
        let name: Rc<str> = Rc::from(decl.name.name.as_str());
        if let Some(sample) = self.sampler(def) {
            return self.sampled(def, sample, rng);
        }
        match &decl.body {
            // A distinct type is the value it holds (spec 2.21).
            TypeBody::Record(r) if r.distinct => {
                let g = self.gen_of(&r.fields.first()?.ty)?;
                self.generate(&g, pick, near, rng, depth + 1)
            }
            TypeBody::Record(r) => {
                for attempt in 0..20 {
                    let p = match (pick, attempt) {
                        (Pick::Edge(i), 0) => Pick::Edge(i),
                        _ => Pick::Random,
                    };
                    let fields = self.generate_fields(&r.fields, p, near, rng, depth)?;
                    let value = Value::record(def, name.clone(), fields, None, None);
                    if self.check_invariants(&value, Span::new(0, 0)).is_ok() {
                        return Some(value);
                    }
                }
                None
            }
            TypeBody::Alias(_) => None,
            TypeBody::Union(vs) => {
                // Deep down, prefer a variant without fields.
                let i = match pick {
                    _ if depth >= MAX_DEPTH => {
                        vs.iter().position(|v| v.fields.is_empty()).unwrap_or(0)
                    }
                    Pick::Edge(i) => i % vs.len(),
                    Pick::Random => rng.below(vs.len()),
                };
                let v = &vs[i];
                let fields = self.generate_fields(&v.fields, pick, near, rng, depth)?;
                Some(Value::variant(
                    def,
                    Rc::from(v.name.name.as_str()),
                    fields,
                    None,
                    None,
                ))
            }
        }
    }

    /// The `sample` function of a type that implements `std.test`'s
    /// `Sample` (spec 11.3).
    pub(super) fn sampler(&self, def: DefId) -> Option<&'a kavach_ast::FnDecl> {
        let res = &self.c.resolution;
        let decl = self.records.get(&def).or_else(|| self.unions.get(&def))?;
        let module = res.modules.iter().find(|m| m.name == "std.test")?;
        let is_sample = decl.implements.iter().any(|t| match &t.kind {
            TypeKind::Named { path, .. } => res
                .uses
                .get(&path.segments[0].span.start)
                .map(|d| &res.defs[*d])
                .is_some_and(|d| {
                    d.name == "Sample"
                        && d.kind == DefKind::Interface
                        && d.span
                            .is_some_and(|s| module.start <= s.start && s.start < module.end)
                }),
            _ => false,
        });
        if !is_sample {
            return None;
        }
        self.methods.get(&def)?.get("sample").copied()
    }

    /// A value from the type's own `sample`, called with a `Gen` seeded
    /// from the test run; one that breaks an invariant is not used.
    fn sampled(
        &mut self,
        def: DefId,
        sample: &'a kavach_ast::FnDecl,
        rng: &mut Rng,
    ) -> Option<Value<'a>> {
        let gen_def = self.c.resolution.builtin_type("std.test", "Gen")?;
        for _ in 0..20 {
            self.gen_rng = Rng::new(rng.next());
            let choices = Value::record(gen_def, Rc::from("Gen"), Vec::new(), None, None);
            let made = self.call_fn(sample, None, vec![(None, choices)], sample.name.span);
            if let Ok(v) = made {
                let ours = matches!(&v, Value::Record { def: d, .. } | Value::Variant { union: d, .. } if *d == def);
                if ours && self.check_invariants(&v, Span::new(0, 0)).is_ok() {
                    return Some(v);
                }
            }
        }
        None
    }

    fn generate_fields(
        &mut self,
        fields: &'a [kavach_ast::Field],
        pick: Pick,
        near: &[i128],
        rng: &mut Rng,
        depth: usize,
    ) -> Option<Vec<Field<'a>>> {
        let mut out = Vec::new();
        for (n, f) in fields.iter().enumerate() {
            let g = self.gen_of(&f.ty)?;
            let p = match pick {
                Pick::Edge(i) => Pick::Edge(i + n),
                Pick::Random => Pick::Random,
            };
            let mut value = self.generate(&g, p, near, rng, depth + 1)?;
            // A scenario looks for its secrets' texts (spec 11.6).
            if f.is_secret && self.scene.is_some() {
                value = self.own_secret(value, rng);
            }
            out.push(Field::declared(f, value));
        }
        Some(out)
    }
}
