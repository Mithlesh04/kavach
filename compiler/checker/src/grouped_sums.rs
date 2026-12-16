// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs.group_by(key).map_values(g => g.sum(f))` on a list or a table (spec 14.2,
//! decision 0135): a sum per key, which the interpreter and native code
//! run as one pass over the items, with no groups made. Here: whether a
//! call is one, so both decide alike, and whether it may run on the GPU
//! (spec 15.5), with the other calls of grouping and tables that may:
//! `g.len()` and `g.count(test)` per key, `count_by`, `unique` and
//! `unique_by`, and a table's `filter`.

use crate::Ty;
use crate::checker::Checker;
use crate::gpu::GpuCall;
use kavach_ast::{Arg, Expr, ExprKind};
use kavach_resolver::Resolution;
use std::collections::HashMap;

/// The parts of a sum per key.
pub struct GroupedSum<'e> {
    /// The list or table grouped.
    pub items: &'e Expr,
    /// `key`, of an item.
    pub key: &'e Expr,
    /// `f`, of an item: what is added.
    pub value: &'e Expr,
    /// The `g.sum(f)` call: its type is each sum's.
    pub sum: &'e Expr,
}

/// `e` as a sum per key, or `None`: `items` is a list or a table, the
/// lambda is `g => g.sum(f)`, and `f` doesn't mention `g`.
pub fn grouped_sum<'e>(
    e: &'e Expr,
    types: &HashMap<(u32, u32), Ty>,
    res: &Resolution,
) -> Option<GroupedSum<'e>> {
    match per_key(e, types, res)? {
        PerKey {
            items,
            key,
            reduce: "sum",
            value: Some(value),
            call,
        } => Some(GroupedSum {
            items,
            key,
            value,
            sum: call,
        }),
        _ => None,
    }
}

/// A reduction per key (spec 15.5): `items.group_by(key).map_values(g =>
/// g.sum(f))`, `g.len()` or `g.count(test)`.
pub struct PerKey<'e> {
    /// The list or table grouped.
    pub items: &'e Expr,
    /// `key`, of an item.
    pub key: &'e Expr,
    /// `sum`, `len` or `count`.
    pub reduce: &'e str,
    /// What `sum` adds, or `count`'s test; none for `len`.
    pub value: Option<&'e Expr>,
    /// The `g.sum(f)`, `g.len()` or `g.count(test)` call.
    pub call: &'e Expr,
}

/// `e` as a reduction per key of a list or a table, or `None`.
pub fn per_key<'e>(
    e: &'e Expr,
    types: &HashMap<(u32, u32), Ty>,
    res: &Resolution,
) -> Option<PerKey<'e>> {
    let parts = per_key_parts(e, res)?;
    // A list, or a `Table` (14.34), whose rows are kept as a list.
    let table = res.builtin_type("std.table", "Table");
    let items = parts.items;
    // From a call whose `MemoryError` goes unhandled (spec 5.10): its value.
    let items_ty = match types.get(&(items.span.start, items.span.end)) {
        Some(Ty::Result(ok, _)) => Some(&**ok),
        t => t,
    };
    match items_ty {
        Some(Ty::List(_)) => Some(parts),
        Some(Ty::Adt(d, _)) if Some(*d) == table => Some(parts),
        _ => None,
    }
}

/// `e` as a reduction per key by its form alone, whatever `items` is:
/// the reduction's lambda, if any, doesn't mention `g`.
fn per_key_parts<'e>(e: &'e Expr, res: &Resolution) -> Option<PerKey<'e>> {
    let (outer, "map_values", [lambda]) = method_call(e)? else {
        return None;
    };
    let (items, "group_by", [key]) = method_call(outer)? else {
        return None;
    };
    let ExprKind::Lambda { params, body } = &lambda.kind else {
        return None;
    };
    let [g] = params.as_slice() else {
        return None;
    };
    let (group, reduce, args) = method_args(body)?;
    let value = match (reduce, args) {
        ("sum" | "count", [a]) if a.name.is_none() => Some(&a.value),
        ("len", []) => None,
        _ => return None,
    };
    let ExprKind::Name(id) = &group.kind else {
        return None;
    };
    let def = |start: &u32| res.uses.get(start).and_then(|&d| res.defs[d].span);
    if def(&id.span.start) != Some(g.name.span) {
        return None;
    }
    let mentioned = value.is_some_and(|v| {
        let inside = v.span.start..v.span.end;
        (res.uses.keys()).any(|s| inside.contains(s) && def(s) == Some(g.name.span))
    });
    (!mentioned).then_some(PerKey {
        items,
        key,
        reduce,
        value,
        call: body,
    })
}

impl Checker<'_> {
    /// The calls of grouping and tables that may run on the GPU (spec
    /// 15.5): a reduction per key (`e` a `map_values` call), a table's
    /// `filter`, and `count_by`, `unique` and `unique_by` of a list or a
    /// table. Each is a candidate whose types lowering checks.
    pub(crate) fn note_gpu_tables(&mut self, e: &Expr, name: &str, recv: &Ty, args: &[Arg]) {
        let keyed = matches!(name, "count_by" | "unique" | "unique_by");
        match (recv, name) {
            (Ty::Map(..), "map_values") => return self.note_gpu_per_key(e),
            (Ty::List(item), _) if keyed => {
                self.note_gpu_map(e.span, item, args, GpuCall::Keyed);
            }
            _ => {}
        }
        if let Some(row) = self.table_row(recv).filter(|_| keyed || name == "filter") {
            let kind = if keyed {
                GpuCall::Keyed
            } else {
                GpuCall::Filter
            };
            self.note_gpu_map(e.span, &row, args, kind);
        }
    }

    /// A `map_values` call `e` that is a reduction per key of a list or
    /// table whose items and lambdas fit the GPU (spec 15.5).
    fn note_gpu_per_key(&mut self, e: &Expr) {
        let Some(parts) = per_key_parts(e, self.res) else {
            return;
        };
        let item = match self
            .type_at(parts.items.type_span())
            .map(|t| self.inf.resolve(&t))
        {
            Some(Ty::List(item)) => *item,
            Some(t) => match self.table_row(&t) {
                Some(row) => row,
                None => return,
            },
            None => return,
        };
        let (mut captures, mut fields) = (Vec::new(), Vec::new());
        let fits = self.item_fn_fits(parts.key, true, &mut captures, &mut fields)
            && (parts.value).is_none_or(|v| self.item_fn_fits(v, true, &mut captures, &mut fields));
        if fits {
            let span = (e.span.start, e.span.end);
            (self.gpu_candidates).push((span, item, captures, fields, GpuCall::GroupSum));
        }
    }
}

/// `base.name(args)`: the base, the method's name and its arguments.
fn method_args(e: &Expr) -> Option<(&Expr, &str, &[Arg])> {
    let ExprKind::Call { callee, args, .. } = &e.kind else {
        return None;
    };
    let ExprKind::Field {
        base,
        name,
        optional: false,
    } = &callee.kind
    else {
        return None;
    };
    Some((base, name.name.as_str(), args))
}

/// `base.name(args)`: the base, the method's name and the arguments'
/// values, for a call with no names on its arguments.
fn method_call(e: &Expr) -> Option<(&Expr, &str, [&Expr; 1])> {
    let (base, name, [arg]) = method_args(e)? else {
        return None;
    };
    arg.name.is_none().then_some((base, name, [&arg.value]))
}
