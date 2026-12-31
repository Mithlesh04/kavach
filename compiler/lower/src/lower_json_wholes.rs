// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode` into a type that holds whole numbers with their own
//! limits (spec 2.1, 2.12): `[UInt<bits: 12>]`, a record with an
//! `Int<range: 1..=65535>` field. Such values are kept in an `Int`, so
//! the type the runtime reads doesn't say their limits. The same holds
//! for a `Decimal<digits: d, places: p>`, kept in a `Decimal`. The call passes
//! a *plan* of where they are, which the decoder walks beside the type
//! (`runtime/native/src/rt_json_wholes.rs` describes its numbers). The
//! plan has the texts and collections with a limit too (`[Int]<max: 2>`,
//! spec 2.12), and also says where a form of a declared union is (`DbError without
//! NotFound`, spec 2.24), whose left-out variants decoding refuses.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{SizeKind, Ty};
use kavach_kir::ir::Shape;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

/// The plan's nodes so far, and the node made for each record or union
/// type, so a type that holds itself refers back to its node.
struct Plan {
    nodes: Vec<Vec<i128>>,
    made: Vec<(Ty, usize)>,
}

impl<'a> Lowerer<'a> {
    /// The plan for the decode at `span`, as numbers: empty when its type
    /// holds no whole number with its own limits.
    pub(crate) fn whole_plan(&mut self, span: ast::Span) -> Lowered<Vec<i128>> {
        // With its forms of declared unions, when it holds one (2.24).
        let key = (span.start, span.end);
        let t = match self.c.made.decoded.get(&key) {
            Some(t) => t.clone(),
            None => match self.c.expr_types.get(&key).cloned() {
                Some(Ty::Result(ok, _)) => *ok,
                Some(t) => t,
                None => return Ok(Vec::new()),
            },
        };
        // `json.items<T>`: each item is decoded as a `T`.
        let t = match t {
            Ty::Builtin("Stream", mut items) if items.len() == 1 => items.remove(0),
            t => t,
        };
        self.plan_of(&t, span)
    }

    /// The plan for a value of type `t`, as `whole_plan`.
    pub(crate) fn plan_of(&mut self, t: &Ty, span: ast::Span) -> Lowered<Vec<i128>> {
        let mut plan = Plan {
            nodes: vec![vec![0]],
            made: Vec::new(),
        };
        if self.plan_node(t, &mut plan, span)? == 0 {
            return Ok(Vec::new());
        }
        Ok(plan.nodes.concat())
    }

    /// The node for `t`, added to `plan`: 0 when it holds nothing of the
    /// kind.
    fn plan_node(&mut self, t: &Ty, plan: &mut Plan, span: ast::Span) -> Lowered<usize> {
        if let Some((_, at)) = plan.made.iter().find(|(m, _)| m == t) {
            return Ok(*at);
        }
        let t = match t {
            // `String<max: 3>`: its own node, with what it holds below.
            Ty::Sized(x, kind @ (SizeKind::Max | SizeKind::Len), n) => {
                let Some(n) = self.number_of(n) else {
                    return Err(self.unsupported("reading JSON into a type with this limit", span));
                };
                let at = plan.nodes.len();
                plan.nodes.push(Vec::new());
                let held = self.plan_node(x, plan, span)? as i128;
                let exact = i128::from(*kind == SizeKind::Len);
                plan.nodes[at] = vec![9, exact, i128::from(n), held];
                return Ok(at);
            }
            Ty::Sized(x, ..) | Ty::Frozen(x, ..) => return self.plan_node(x, plan, span),
            // In a generic function, the type this copy is made for.
            Ty::Param(d) => {
                return match self.wholes.get(d).cloned() {
                    Some(t) => self.plan_node(&t, plan, span),
                    None => Ok(0),
                };
            }
            t => t,
        };
        if !self.holds_whole(t, true) {
            return Ok(0);
        }
        let at = plan.nodes.len();
        plan.nodes.push(Vec::new());
        let node = match t {
            // `Decimal<digits: d, places: p>` (spec 2.1).
            Ty::Prim(kavach_checker::Prim::Places(d, p)) => vec![7, i128::from(*d), i128::from(*p)],
            Ty::Prim(p) => {
                let (lo, hi) = p.int_range().unwrap_or((0, 0));
                let (bits, signed) = match p {
                    kavach_checker::Prim::Bits(n, signed) => (i128::from(*n), *signed),
                    _ => (0, true),
                };
                vec![1, lo, hi, bits, i128::from(signed)]
            }
            Ty::List(x) | Ty::Set(x) | Ty::Optional(x) => {
                vec![2, self.plan_node(x, plan, span)? as i128]
            }
            Ty::Map(k, v) => {
                let k = self.plan_node(k, plan, span)? as i128;
                vec![3, k, self.plan_node(v, plan, span)? as i128]
            }
            Ty::Tuple(ts) => {
                let mut node = vec![4, ts.len() as i128];
                for t in ts {
                    node.push(self.plan_node(t, plan, span)? as i128);
                }
                node
            }
            // `DbError without NotFound`: the variants kept, by their
            // place, and the type as written, for the problem (2.24).
            Ty::Variants(base, kept, made) => {
                let mut node = vec![8, self.plan_node(base, plan, span)? as i128];
                let ty = self.kir_type(base, span)?;
                let names: Vec<String> = match self.shapes.shape(ty) {
                    Some(Shape::Union { variants, .. }) => {
                        variants.iter().map(|v| v.name.clone()).collect()
                    }
                    _ => Vec::new(),
                };
                let at = |k: &String| names.iter().position(|n| n == k);
                let kept: Vec<i128> = kept.iter().filter_map(at).map(|i| i as i128).collect();
                node.push(kept.len() as i128);
                node.extend(kept);
                let written = made.written().unwrap_or_default();
                node.push(written.len() as i128);
                node.extend(written.bytes().map(i128::from));
                node
            }
            // An inline union: each member the one field of its variant.
            Ty::Union(ts) => {
                let mut node = vec![6, ts.len() as i128];
                for t in ts {
                    node.extend([1, self.plan_node(t, plan, span)? as i128]);
                }
                node
            }
            Ty::Anon(..) | Ty::Adt(..) => {
                if matches!(t, Ty::Adt(..)) {
                    plan.made.push((t.clone(), at));
                }
                self.plan_fields(t, plan, span)?
            }
            _ => vec![0],
        };
        plan.nodes[at] = node;
        Ok(at)
    }

    /// The node of record, union or anonymous record `t`: each variant's
    /// fields, or the record's, in the order of its shape.
    fn plan_fields(&mut self, t: &Ty, plan: &mut Plan, span: ast::Span) -> Lowered<Vec<i128>> {
        // `Box<[Int]<max: 1>>` runs as a `Box<[Int]>`.
        let ty = self.kir_type(&crate::lower_unknown::plain(t), span)?;
        let shape = self.shapes.shape(ty).cloned();
        let (union, groups): (bool, Vec<Vec<Option<Ty>>>) = match (t, shape) {
            (Ty::Anon(fs, _), Some(Shape::Record { fields, .. })) => {
                let of = |name: &str| fs.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone());
                (false, vec![fields.iter().map(|f| of(&f.name)).collect()])
            }
            (Ty::Adt(def, args), Some(Shape::Record { fields, .. })) => {
                let params = self.params_of(*def, args);
                let types = fields.iter().map(|f| self.field_ty(*def, &f.name, &params));
                (false, vec![types.collect()])
            }
            (Ty::Adt(def, args), Some(Shape::Union { variants, .. })) => {
                let params = self.params_of(*def, args);
                let defs = &self.c.resolution.defs;
                let groups = (variants.iter())
                    .map(|v| {
                        let owner = (0..defs.len()).find(|d| {
                            defs[*d].name == v.name
                                && matches!(defs[*d].kind, DefKind::Variant { of } if of == *def)
                        });
                        (v.fields.iter())
                            .map(|f| owner.and_then(|o| self.field_ty(o, &f.name, &params)))
                            .collect()
                    })
                    .collect();
                (true, groups)
            }
            _ => return Ok(vec![0]),
        };
        let mut node = if union {
            vec![6, groups.len() as i128]
        } else {
            vec![5]
        };
        for types in groups {
            node.push(types.len() as i128);
            for t in types {
                let part = match t {
                    Some(t) => self.plan_node(&t, plan, span)?,
                    None => 0,
                };
                node.push(part as i128);
            }
        }
        Ok(node)
    }

    /// What `def`'s type parameters stand for, given its type arguments.
    fn params_of(&self, def: DefId, args: &[Ty]) -> HashMap<DefId, Ty> {
        (self.type_generics(def).into_iter())
            .zip(args.iter().cloned())
            .collect()
    }

    /// The type of field `name` of record or variant `owner`.
    fn field_ty(&self, owner: DefId, name: &str, params: &HashMap<DefId, Ty>) -> Option<Ty> {
        let key = (owner, name.to_string());
        let t = (self.c.made.fields.get(&key)).or_else(|| self.c.field_types.get(&key))?;
        Some(substitute(t, params))
    }

    /// Whether `t` holds a whole number with its own limits, at any depth;
    /// with `fields`, in a record's or union's fields too.
    pub(crate) fn holds_whole(&self, t: &Ty, fields: bool) -> bool {
        let limited = fields.then(|| self.limits.types.get_or_init(|| limited_types(self.c)));
        holds(t, &|d| self.wholes.contains_key(&d), limited)
    }
}

/// Whether `t` holds a number with its own limits, where `param` says it
/// of a type parameter; with `limited`, the records and unions whose
/// fields hold one, there too.
fn holds(t: &Ty, param: &dyn Fn(DefId) -> bool, limited: Option<&HashSet<DefId>>) -> bool {
    let one = |t: &Ty| holds(t, param, limited);
    match t {
        Ty::Prim(p) => p.is_narrow() || matches!(p, kavach_checker::Prim::Places(..)),
        Ty::Variants(..) | Ty::Sized(_, SizeKind::Max | SizeKind::Len, _) => true,
        Ty::Param(d) => param(*d),
        Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Sized(x, ..) | Ty::Frozen(x, ..) => one(x),
        Ty::Map(k, v) | Ty::Result(k, v) => one(k) || one(v),
        Ty::Tuple(ts) | Ty::Union(ts) | Ty::Builtin(_, ts) => ts.iter().any(one),
        Ty::Anon(fs, _) => fs.iter().any(|(_, t)| one(t)),
        Ty::Adt(def, args) => args.iter().any(one) || limited.is_some_and(|l| l.contains(def)),
        _ => false,
    }
}

/// The records and unions of the program whose fields hold a number with
/// its own limits, at any depth.
fn limited_types(c: &kavach_driver::Compiled) -> HashSet<DefId> {
    let whose = |d: DefId| match c.resolution.defs[d].kind {
        DefKind::Variant { of } => of,
        _ => d,
    };
    let mut found: HashSet<DefId> = c.made.fields.keys().map(|(d, _)| whose(*d)).collect();
    loop {
        let before = found.len();
        for ((d, _), t) in &c.field_types {
            if !found.contains(&whose(*d)) && holds(t, &|_| false, Some(&found)) {
                found.insert(whose(*d));
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// `t` with each type parameter in `params` replaced by its type.
pub(crate) fn substitute(t: &Ty, params: &HashMap<DefId, Ty>) -> Ty {
    let all = |ts: &[Ty]| ts.iter().map(|t| substitute(t, params)).collect();
    let one = |t: &Ty| Box::new(substitute(t, params));
    match t {
        Ty::Param(d) => params.get(d).cloned().unwrap_or(Ty::Param(*d)),
        Ty::List(t) => Ty::List(one(t)),
        Ty::Set(t) => Ty::Set(one(t)),
        Ty::Optional(t) => Ty::Optional(one(t)),
        Ty::Map(k, v) => Ty::Map(one(k), one(v)),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        Ty::Union(ts) => Ty::Union(all(ts)),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        Ty::Sized(x, k, n) => Ty::Sized(one(x), *k, one(n)),
        Ty::Variants(x, kept, m) => Ty::Variants(one(x), kept.clone(), m.clone()),
        Ty::Anon(fs, m) => Ty::Anon(
            fs.iter()
                .map(|(n, t)| (n.clone(), substitute(t, params)))
                .collect(),
            m.clone(),
        ),
        t => t.clone(),
    }
}
