// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More methods of built-in types (spec 14.2): of text, lists, regular
//! expressions and sets, beyond those the interpreter runs itself.

use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_kir::RtOp;
use kavach_runtime_core::regex::Pattern;
use std::cmp::Ordering;
use std::rc::Rc;

fn int<'v>(n: usize) -> Value<'v> {
    Value::Int(n as i128, Prim::Int)
}

impl<'a> Interp<'a> {
    /// More methods of built-in types (spec 14.2), or `None` if `name`
    /// isn't one of them.
    pub(crate) fn more_method(
        &mut self,
        recv: &Value<'a>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        if let Some(v) = self.number_method(recv, name, args, span)? {
            return Ok(Some(v));
        }
        Ok(Some(match (recv, name) {
            (Value::Str(s), _) => return Ok(self.more_text(s, name, args)),
            (Value::Regex(r), _) => return self.regex_method(r, name, args, span).map(Some),
            (Value::List(items), _) => return self.more_list(items, name, args, span),
            (Value::Set(set), _) => match name {
                // A set walks as the list of its items, in insertion order;
                // `map` and `filter` give a set (spec 2.2).
                "any" | "all" | "sum" | "count" | "find" | "map" | "filter" | "for_each"
                | "fold" => {
                    let items = set.entries().map(|(k, _)| k.clone()).collect();
                    let walked = self.builtin_method(
                        Value::List(Rc::new(items)),
                        name,
                        args.to_vec(),
                        span,
                    )?;
                    match (name, walked) {
                        ("map" | "filter", Value::List(xs)) => {
                            self.set_of(Rc::unwrap_or_clone(xs).into_vec())
                        }
                        (_, v) => v,
                    }
                }
                _ => return Ok(None),
            },
            _ => return Ok(None),
        }))
    }

    fn more_text(&self, s: &str, name: &str, args: &[Value<'a>]) -> Option<Value<'a>> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(t)) => t.to_string(),
            _ => String::new(),
        };
        Some(match name {
            // `s.view()`: all of it; a view is its text here (spec 2.18).
            "view" | "to_string" if args.is_empty() => self.str_value(s),
            // A view's `find` (spec 2.18); text's `index_of` is in the
            // catalog.
            "find" => self.index_of(s, &text(0)),
            _ => return None,
        })
    }

    fn more_list(
        &mut self,
        items: &Rc<crate::items::Items<'a>>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        let order = crate::ops::list_order;
        let arg = args.first().cloned().unwrap_or(Value::Unit);
        let list = |xs: Vec<Value<'a>>| Value::List(Rc::new(xs.into()));
        Ok(Some(match name {
            // `f` on every item, in order, for what it does (spec 14.2).
            "for_each" => {
                for item in items.iter() {
                    self.call_value(arg.clone(), vec![item.clone()], span)?;
                }
                Value::Unit
            }
            // `f(so_far, item)` on every item, from `start` (spec 14.2).
            "fold" => {
                let f = args.get(1).cloned().unwrap_or(Value::Unit);
                let mut so_far = arg;
                for item in items.iter() {
                    so_far = self.call_value(f.clone(), vec![so_far, item.clone()], span)?;
                }
                so_far
            }
            // The first item `f` passes, or the last; every item is visited.
            "find_index" | "find_last_index" => {
                let mut found = None;
                for (i, item) in items.iter().enumerate() {
                    let passed = self.call_value(arg.clone(), vec![item.clone()], span)?;
                    if passed == Value::Bool(true) && (found.is_none() || name == "find_last_index")
                    {
                        found = Some(i);
                    }
                }
                found.map_or(Value::None, int)
            }
            "join" => {
                let parts: Vec<String> = items.iter().map(|v| v.display()).collect();
                self.str_value(&parts.join(&arg.display()))
            }
            // A program's own type sorts by its `compare` (spec 1.8).
            "sort" if self.own_order(&items.to_vec()) => {
                let xs = items.to_vec();
                let at = self.sorted_positions(&xs, span)?;
                list(at.into_iter().map(|i| xs[i].clone()).collect())
            }
            "sort" => {
                let mut xs = items.to_vec();
                xs.sort_by(order);
                list(xs)
            }
            "find" | "count" => {
                let mut found = Vec::new();
                for x in items.iter() {
                    if self.call_value(arg.clone(), vec![x.clone()], span)? == Value::Bool(true) {
                        found.push(x.clone());
                    }
                }
                match name {
                    "find" => found.into_iter().next().unwrap_or(Value::None),
                    _ => int(found.len()),
                }
            }
            "min" | "max" if self.own_order(&items.to_vec()) => {
                let xs = items.to_vec();
                let best = self.best_position(&xs, name == "max", span)?;
                best.map_or(Value::None, |i| xs[i].clone())
            }
            // A tie keeps the first, such as `-0.0` before `0.0`.
            "min" | "max" => {
                let way = match name {
                    "min" => Ordering::Less,
                    _ => Ordering::Greater,
                };
                items
                    .iter()
                    .reduce(|best, x| if order(x, best) == way { x } else { best })
                    .cloned()
                    .unwrap_or(Value::None)
            }
            _ => return Ok(None),
        }))
    }

    /// A method of a list or ring the catalog gives op `op` (spec 2.2,
    /// 14.2).
    pub(crate) fn list_op(
        &mut self,
        op: RtOp,
        items: &Rc<crate::items::Items<'a>>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let order = crate::ops::list_order;
        let arg = args.first().cloned().unwrap_or(Value::Unit);
        let list = |xs: Vec<Value<'a>>| Value::List(Rc::new(xs.into()));
        Ok(match op {
            RtOp::ListLen => int(items.len()),
            RtOp::ListIsEmpty => Value::Bool(items.is_empty()),
            RtOp::ListIsFull => Value::Bool(items.is_full()),
            // A ring's items as a list, with no limit (spec 2.2).
            RtOp::ListNoLimit => list(items.to_vec()),
            RtOp::ListGet => match arg {
                Value::Int(i, _) => usize::try_from(i)
                    .ok()
                    .and_then(|i| items.get(i).cloned())
                    .unwrap_or(Value::None),
                _ => Value::None,
            },
            RtOp::ListFirst => items.first().cloned().unwrap_or(Value::None),
            RtOp::ListLast => items.last().cloned().unwrap_or(Value::None),
            RtOp::ListContains => Value::Bool(items.contains(&arg)),
            RtOp::ListIndexOf => items
                .iter()
                .position(|x| *x == arg)
                .map_or(Value::None, int),
            RtOp::ListSortBy => {
                let mut keyed = Vec::new();
                for x in items.iter() {
                    keyed.push((
                        self.call_value(arg.clone(), vec![x.clone()], span)?,
                        x.clone(),
                    ));
                }
                let keys: Vec<Value<'a>> = keyed.iter().map(|(k, _)| k.clone()).collect();
                if self.own_order(&keys) {
                    let at = self.sorted_positions(&keys, span)?;
                    return Ok(list(at.into_iter().map(|i| keyed[i].1.clone()).collect()));
                }
                keyed.sort_by(|a, b| order(&a.0, &b.0));
                list(keyed.into_iter().map(|(_, x)| x).collect())
            }
            // The first item of the smallest key, or of the largest, in
            // the order `sort_by` uses (spec 14.2).
            RtOp::ListMinBy | RtOp::ListMaxBy => {
                let mut keys = Vec::new();
                for x in items.iter() {
                    keys.push(self.call_value(arg.clone(), vec![x.clone()], span)?);
                }
                if self.own_order(&keys) {
                    let best = self.best_position(&keys, op == RtOp::ListMaxBy, span)?;
                    return Ok(best.map_or(Value::None, |i| items.to_vec()[i].clone()));
                }
                let mut best: Option<(Value<'a>, Value<'a>)> = None;
                for (x, k) in items.iter().zip(keys) {
                    let better = best.as_ref().is_none_or(|(b, _)| match op {
                        RtOp::ListMinBy => order(&k, b).is_lt(),
                        _ => order(&k, b).is_gt(),
                    });
                    if better {
                        best = Some((k, x.clone()));
                    }
                }
                best.map_or(Value::None, |(_, x)| x)
            }
            _ => return Err(self.panic(format!("lists have no method `{name}`"), span)),
        })
    }

    /// A method of a compiled regular expression (spec 14.8).
    fn regex_method(&self, r: &Pattern, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let strs =
            |xs: Vec<String>| Value::List(Rc::new(xs.iter().map(|x| self.str_value(x)).collect()));
        let gave_up = |_| {
            self.panic(
                "regex gave up: this advanced pattern needed too much work on this text (spec 14.8)",
                span,
            )
        };
        let t = text(0);
        Ok(match name {
            "is_match" => Value::Bool(r.is_match(&t).map_err(gave_up)?),
            "find" => r
                .find(&t)
                .map_err(gave_up)?
                .map_or(Value::None, |m| self.str_value(&m)),
            "find_all" => strs(r.find_all(&t).map_err(gave_up)?),
            "split" => strs(r.split(&t).map_err(gave_up)?),
            "captures" => match r.captures(&t).map_err(gave_up)? {
                Some(groups) => Value::List(Rc::new(
                    groups
                        .iter()
                        .map(|g| g.as_ref().map_or(Value::None, |s| self.str_value(s)))
                        .collect(),
                )),
                None => Value::None,
            },
            "named_captures" => match r.named_captures(&t).map_err(gave_up)? {
                Some(pairs) => {
                    let mut map = MapValue::default();
                    for (k, v) in pairs {
                        map.insert(self.str_value(&k), self.str_value(&v));
                    }
                    Value::Map(Rc::new(map))
                }
                None => Value::None,
            },
            "replace" | "replace_all" => self.str_value(
                &r.replace(&t, &text(1), name == "replace_all")
                    .map_err(gave_up)?,
            ),
            _ => return Err(self.panic(format!("a regex has no method `{name}`"), span)),
        })
    }

    /// `Set.of(a, b, …)`.
    pub(crate) fn set_of(&self, values: Vec<Value<'a>>) -> Value<'a> {
        let mut set = MapValue::default();
        for v in values {
            set.insert(v, Value::Unit);
        }
        Value::Set(Rc::new(set))
    }
}
