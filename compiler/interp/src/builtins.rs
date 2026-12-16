// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Prelude functions (spec 10.2) and methods of built-in types.

use crate::calls::Args;
use crate::interp::Interp;
use crate::ops::{fits, int_range};
use crate::value::{Eval, Flow, Value};
use kavach_ast::{BinaryOp, Expr, ExprKind, Span};
use kavach_checker::Prim;
use std::cell::RefCell;
use std::rc::Rc;

impl<'a> Interp<'a> {
    pub(crate) fn builtin_fn(&mut self, name: &str, mut args: Args<'a>, span: Span) -> Eval<'a> {
        // `try List<Int, max: 2>(xs)`, `Ring<T, max: n>(items)` (2.9).
        if let Some(made) = self.sized_builtin(name, &mut args, span) {
            return made;
        }
        if name == "Bytes" {
            let list = args.into_iter().next().map_or(Value::Unit, |(_, v)| v);
            return Ok(self.bytes_of(list));
        }
        if name == "TextBuilder" {
            return Ok(self.text_builder(args.into_iter().map(|(_, v)| v).collect()));
        }
        // `Error("disk full")`: an error that is only its message (spec 5.5).
        if name == "Error" {
            return Ok(args.into_iter().next().map_or(Value::Unit, |(_, v)| v));
        }
        if name == "Channel" {
            // Both are named, in any order (spec 9.4).
            let one = args.iter().any(|(_, v)| *v == Value::Bool(true));
            let capacity = (args.into_iter().map(|(_, v)| v)).find(|v| matches!(v, Value::Int(..)));
            let (capacity, one_sender) = (capacity.unwrap_or(Value::Unit), one);
            return self.new_channel(capacity, one_sender, span);
        }
        if name == "site_id" {
            return Ok(self.site_id());
        }
        if name == "random_bits" || name == "random_ints" {
            self.refuse_random(span)?;
        }
        if name == "random_bits" {
            let bits = self.random_bits(span)?;
            return Ok(Value::Int(bits as i64 as i128, Prim::Int));
        }
        if name == "random_ints" {
            return self.random_ints(&args, span);
        }
        // `std.tensor`'s memory, asked for at once (spec 5.10). Past the
        // machine's memory, or 1 GB under `kavach test` (11.9), each
        // number at its own size as native code holds it, is refused
        // before asking; the system's refusal is given back here, not the
        // end of the program (5.6).
        if name == "room_for" {
            let n = match args.first() {
                Some((_, Value::Int(n, _))) => usize::try_from(*n).unwrap_or(0),
                _ => 0,
            };
            let bytes = n.saturating_mul(self.item_size_at(span));
            #[cfg(feature = "system")]
            let past = kavach_runtime_process::machine::past_memory(bytes);
            #[cfg(not(feature = "system"))]
            let past = bytes > isize::MAX as usize;
            let past = past || (self.no_changes && bytes > kavach_runtime_core::MAX_REPEAT);
            let mut items: Vec<Value<'a>> = Vec::new();
            let refused = past
                || kavach_runtime_core::refusals::given_back(|| items.try_reserve_exact(n))
                    .is_err();
            if refused {
                let why = kavach_runtime_core::no_room(n);
                return Err(Flow::Fail(Value::BuiltinError(why.into())));
            }
            return Ok(Value::List(Rc::new(items.into())));
        }
        if name == "test_random" {
            let span_of = match args.first() {
                Some((_, Value::Int(n, _))) => (*n).max(0),
                _ => 0,
            };
            let n = self.gen_rng.range(0, span_of);
            return Ok(Value::Int(n, kavach_checker::Prim::Int));
        }
        // `print(a, b, sep: s, end: e)` and `debug(…)` (spec 1.10).
        if name == "print" || name == "debug" {
            return self.print_call(name, args, span);
        }
        if name == "log_write" {
            let mut values = args.into_iter().map(|(_, v)| v);
            let level = match values.next() {
                Some(Value::Int(n, _)) => n as i64,
                _ => 1,
            };
            let line = values.next().map_or(String::new(), |v| v.display());
            let event = values.next().unwrap_or(Value::Unit);
            return self.log_write(level, &line, &event, span);
        }
        let arg = args
            .into_iter()
            .next()
            .map(|(_, v)| v)
            .unwrap_or(Value::Unit);
        match name {
            "panic" => Err(self.panic(arg.display(), span)),
            // `sum(amount)` in a `limit` rule: the window's total with this
            // call's amount added (spec 8.3).
            "sum" => {
                let Some(totals) = self.totals.as_mut() else {
                    return Err(self.panic("`sum` is only for `limit` rules", span));
                };
                totals.added = Some(arg.clone());
                totals.used = true;
                let shown = totals.shown.clone();
                match totals.sum.clone() {
                    // A total that doesn't fit panics, naming the rule (8.3).
                    Some(before) => self.arith(BinaryOp::Add, before, arg, span).map_err(|_| {
                        self.panic(
                            format!("overflow: the total of {shown} doesn't fit in its type"),
                            span,
                        )
                    }),
                    None => Ok(arg),
                }
            }
            "reveal" => Ok(arg),
            "Shared" => {
                let v = Rc::new(RefCell::new(arg));
                if let Some(tasks) = &self.tasks {
                    tasks.made_shared(&v, span.start);
                }
                Ok(Value::Shared(v))
            }
            "env" => {
                // A wrong line in the `.env` file ends the program at its
                // first `env` call, as in native code (spec 10.13).
                if !self.faking("Env")
                    && let Err(why) = kavach_runtime_core::env_file::load_once()
                {
                    self.err.push_str(&format!("error: {why}\n"));
                    return Err(Flow::Exit(2));
                }
                match self.env_value(&arg.display(), span)? {
                    Some(v) => Ok(self.str_value(&v)),
                    None => Err(Flow::Fail(Value::BuiltinError(
                        kavach_runtime_core::env_file::not_set(&arg.display()).into(),
                    ))),
                }
            }
            "alloc" | "free" => {
                Err(self.panic(crate::statics::raw_memory(&format!("`{name}`")), span))
            }
            _ => self.convert(name, arg, span),
        }
    }

    /// `list.push(x)`, `map.insert(k, v)`, `b.push_varint(n)`: returns the
    /// changed receiver.
    pub(crate) fn mutate(
        &mut self,
        receiver: Value<'a>,
        name: &str,
        args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let mut args = args.into_iter().map(|(_, v)| v);
        match (receiver, name) {
            (Value::List(mut items), "push") => {
                let item = args.next().unwrap_or(Value::Unit);
                crate::items::push(&mut items, item).map_err(|m| self.panic(m, span))?;
                Ok(Value::List(items))
            }
            (Value::List(items), "swap") => self.list_swap(items, args, span),
            (Value::List(items), "insert") => self.list_insert(items, args, span),
            (Value::Set(mut set), "add") => {
                let item = args.next().unwrap_or(Value::Unit);
                set.room_for(&item, "set")
                    .map_err(|m| self.panic(m, span))?;
                Rc::make_mut(&mut set).insert(item, Value::Unit);
                Ok(Value::Set(set))
            }
            (Value::Set(mut set), "remove") => {
                Rc::make_mut(&mut set).remove(&args.next().unwrap_or(Value::Unit));
                Ok(Value::Set(set))
            }
            (Value::Map(mut m), "remove") => {
                Rc::make_mut(&mut m).remove(&args.next().unwrap_or(Value::Unit));
                Ok(Value::Map(m))
            }
            // `b.push_varint(n)`, `b.push_svarint(n)`: LEB128 (spec 2.13).
            (Value::Bytes(mut b), "push_varint" | "push_svarint") => {
                let n = match args.next() {
                    Some(Value::Int(n, _)) => n,
                    _ => 0,
                };
                let out = Rc::make_mut(&mut b);
                match name {
                    "push_varint" => kavach_runtime_core::push_varint(out, n as u64),
                    _ => kavach_runtime_core::push_svarint(out, n as i64),
                }
                Ok(Value::Bytes(b))
            }
            // A `TextBuilder` (spec 2.18).
            (Value::Str(s), _) => self.builder_change(s, name, args.collect(), span),
            (other, _) => {
                Err(self.panic(format!("{} has no method `{name}`", other.display()), span))
            }
        }
    }

    /// The size in bytes of an item of the list that the call at `span`
    /// makes (`room_for`): a number's own size, 8 for any other item.
    fn item_size_at(&self, span: Span) -> usize {
        let ty = match self.c.expr_types.get(&(span.start, span.end)) {
            Some(kavach_checker::Ty::Result(ok, _)) => self.concrete(ok),
            Some(ty) => self.concrete(ty),
            None => return 8,
        };
        match ty {
            kavach_checker::Ty::List(item) => match *item {
                kavach_checker::Ty::Prim(p) => crate::bytes::size_of(p),
                _ => 8,
            },
            _ => 8,
        }
    }

    /// The numbers of range `a..b` as a list. More than Kavach makes in
    /// one go is a panic, not a crash of the interpreter (spec 5.6). The
    /// 1 GB counts each number at its own size, as native code does, not
    /// at the interpreter's larger `Value`.
    pub(crate) fn range_list(&self, a: i128, b: i128, k: Prim, span: Span) -> Eval<'a> {
        self.range_items(a, b, k).map_err(|n| {
            let message = format!("out of memory: a list of the {n} numbers of a range");
            self.panic(message, span)
        })
    }

    /// `(a..b).to_list()`: past 1 GB, a `MemoryError` whose message names
    /// the chain that needs no list (spec 5.10).
    fn range_to_list(&self, a: i128, b: i128, k: Prim) -> Eval<'a> {
        self.range_items(a, b, k).map_err(|n| {
            let why = format!(
                "out of memory: a list of the {n}{}",
                kavach_runtime_core::RANGE_LIST_HELP
            );
            Flow::Fail(Value::BuiltinError(why.into()))
        })
    }

    /// The receiver `base` of method `name`. A range of numbers wider
    /// than 64 bits is a list once made, so `(a..b).to_list()` of one
    /// checks its size first: past 1 GB, a `MemoryError` (spec 5.10).
    #[inline]
    pub(crate) fn receiver(&mut self, base: &'a Expr, name: &str) -> Eval<'a> {
        if let ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), l, r) =
            &base.kind
            && name == "to_list"
        {
            let (a, b) = (self.eval(l)?, self.eval(r)?);
            if let (Value::Wide(x, p), Value::Wide(y, _)) = (&a, &b) {
                let inclusive = *op == BinaryOp::RangeInclusive;
                return self.wide_list(x, y, *p, inclusive).map_err(|n| {
                    let why = format!(
                        "out of memory: a list of the {n}{}",
                        kavach_runtime_core::RANGE_LIST_HELP
                    );
                    Flow::Fail(Value::BuiltinError(why.into()))
                });
            }
            return self.range(*op, a, b, base.span);
        }
        let v = self.eval(base)?;
        Ok(match &v {
            // A method of the error, past its context (spec 5.7).
            Value::Context(..) => crate::error_values::bare(&v).clone(),
            _ => v,
        })
    }

    /// The numbers of `a..b` as a list, or their count when they are
    /// more than Kavach makes in one go.
    fn range_items(&self, a: i128, b: i128, k: Prim) -> Result<Value<'a>, usize> {
        let n = usize::try_from((b - a).max(0)).unwrap_or(usize::MAX);
        let mut items: Vec<Value<'a>> = Vec::new();
        let size = match k {
            Prim::Int8 | Prim::UInt8 => 1,
            Prim::Int16 | Prim::UInt16 => 2,
            Prim::Int32 | Prim::UInt32 => 4,
            _ => 8,
        };
        let bytes = n.saturating_mul(size);
        if bytes > kavach_runtime_core::MAX_REPEAT || items.try_reserve_exact(n).is_err() {
            return Err(n);
        }
        items.extend((a..b).map(|n| Value::Int(n, k)));
        Ok(Value::List(Rc::new(items.into())))
    }

    pub(crate) fn builtin_method(
        &mut self,
        recv: Value<'a>,
        name: &str,
        args: Vec<Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        // A range is the list of its numbers to the list methods (spec 2.2).
        let recv = match recv {
            Value::Range(a, b, k) if name == "to_list" => return self.range_to_list(a, b, k),
            Value::Range(a, b, k) => self.range_list(a, b, k, span)?,
            r => r,
        };
        // A present optional is the value itself (spec 2.7), so these come
        // first, whatever kind of value it holds: only optionals have them.
        if args.is_empty() && !matches!(recv, Value::None) {
            match name {
                "unwrap" => return Ok(recv),
                "is_some" | "is_none" => return Ok(Value::Bool(name == "is_some")),
                _ => {}
            }
        }
        // Text and the others the catalog gives an op (decision 0168).
        if let Some(op) = crate::text_methods::catalog_op(&recv, name) {
            return self.catalog_call(op, &recv, name, &args, span);
        }
        if let Value::Socket(s) = &recv {
            return self.socket_method(s, name, &args, None, span);
        }
        if let Value::FakeConn(c) = &recv {
            return self.fake_conn_method(c, name, &args);
        }
        if let Value::Bytes(b) = &recv {
            return self.bytes_method(b, name, &args, span);
        }
        if let Some(v) = self.more_method(&recv, name, &args, span)? {
            return Ok(v);
        }
        let arg = args.first().cloned().unwrap_or(Value::Unit);
        match (recv, name) {
            (Value::List(items), "parallel_map") => {
                self.parallel_map(&items, arg, args.get(1).cloned(), span)
            }
            (Value::List(items), _) => self.list_method(items, name, arg, span),
            (Value::Str(s), _) => self.string_method(&s, name, &arg, span),
            // `wrapping_add` and the others, at a wide type's width.
            (Value::Wide(n, p), _)
                if name.starts_with("wrapping_") || name.starts_with("checked_") =>
            {
                match arg {
                    Value::Wide(m, _) => self.wide_op(name, &n, &m, p, span),
                    _ => Err(self.panic("expected an integer", span)),
                }
            }
            (Value::Int(n, p), _) => {
                let Value::Int(m, _) = arg else {
                    return Err(self.panic("expected an integer", span));
                };
                let exact = match name {
                    "wrapping_add" | "checked_add" => n.checked_add(m),
                    "wrapping_sub" | "checked_sub" => n.checked_sub(m),
                    "wrapping_mul" | "checked_mul" => n.checked_mul(m),
                    "checked_div" if m == 0 => None,
                    "checked_div" => n.checked_div(m),
                    "checked_pow" if m < 0 => None,
                    "checked_pow" => kavach_runtime_core::int_pow(n, m),
                    _ => {
                        return Err(
                            self.panic(format!("{} has no method `{name}`", p.name()), span)
                        );
                    }
                };
                if name.starts_with("wrapping") {
                    let (lo, hi) = int_range(p);
                    let wrapped = exact.map_or(0, |x| (x - lo).rem_euclid(hi - lo + 1) + lo);
                    return Ok(Value::Int(wrapped, p));
                }
                Ok(exact
                    .and_then(|x| fits(x, p))
                    .map_or(Value::None, |x| Value::Int(x, p)))
            }
            (Value::None, "unwrap") => Err(self.panic("`.unwrap()` on `none`", span)),
            (Value::None, "is_none") => Ok(Value::Bool(true)),
            (Value::None, "is_some") => Ok(Value::Bool(false)),
            (Value::Shared(cell), "update" | "update_with") => {
                self.shared_update(&cell, arg, name == "update_with", span)
            }
            // `spawn` runs at once, so a task's value is ready.
            (v, "wait") => Ok(v),
            (other, _) => {
                Err(self.panic(format!("{} has no method `{name}`", other.display()), span))
            }
        }
    }

    fn list_method(
        &mut self,
        items: Rc<crate::items::Items<'a>>,
        name: &str,
        arg: Value<'a>,
        span: Span,
    ) -> Eval<'a> {
        let int = |n: usize| Value::Int(n as i128, Prim::Int);
        Ok(match name {
            "enumerate" => Value::List(Rc::new(
                items
                    .iter()
                    .cloned()
                    .enumerate()
                    .map(|(i, v)| Value::Tuple(vec![int(i), v]))
                    .collect(),
            )),
            "filter" | "map" | "any" | "all" | "flat_map" | "sum" => {
                let mut mapped = Vec::new();
                for item in items.iter() {
                    mapped.push(self.call_value(arg.clone(), vec![item.clone()], span)?);
                }
                match name {
                    "filter" => Value::List(Rc::new(
                        items
                            .iter()
                            .zip(&mapped)
                            .filter(|(_, keep)| **keep == Value::Bool(true))
                            .map(|(v, _)| v.clone())
                            .collect(),
                    )),
                    "map" => Value::List(Rc::new(mapped.into())),
                    "any" => Value::Bool(mapped.contains(&Value::Bool(true))),
                    "all" => Value::Bool(mapped.iter().all(|v| *v == Value::Bool(true))),
                    "flat_map" => Value::List(Rc::new(
                        mapped
                            .into_iter()
                            .flat_map(|v| match v {
                                Value::List(xs) => Rc::unwrap_or_clone(xs).into_vec(),
                                v => vec![v],
                            })
                            .collect(),
                    )),
                    _ => {
                        // Floats add exactly, rounded once (spec 14.2).
                        let call_ty = self.c.expr_types.get(&(span.start, span.end));
                        if let Some(kavach_checker::Ty::Prim(p @ (Prim::Float | Prim::Float32))) =
                            call_ty
                        {
                            return Ok(crate::numbers::exact_sum(&mapped, *p));
                        }
                        let mut values = mapped.into_iter();
                        let mut total = values.next().unwrap_or_else(|| self.sum_zero(span));
                        for v in values {
                            total = self.arith(BinaryOp::Add, total, v, span)?;
                        }
                        total
                    }
                }
            }
            _ => return Err(self.panic(format!("lists have no method `{name}`"), span)),
        })
    }

    /// An empty sum, call `span`'s: the zero of the call's type, `0.0` for
    /// a `Float` lambda, as native code gives.
    pub(crate) fn sum_zero(&self, span: Span) -> Value<'a> {
        match self.c.expr_types.get(&(span.start, span.end)) {
            Some(kavach_checker::Ty::Prim(Prim::Float)) => Value::Float(0.0),
            Some(kavach_checker::Ty::Prim(Prim::Float32)) => Value::Float32(0.0),
            Some(kavach_checker::Ty::Prim(Prim::Decimal)) => crate::bigint::decimal_value(
                kavach_runtime_core::AnyDecimal::parse("0").expect("0 is a number"),
            ),
            Some(kavach_checker::Ty::Prim(p)) if p.is_int() => Value::Int(0, *p),
            _ => Value::Int(0, Prim::Int),
        }
    }

    /// `s.compare(t)` (spec 2.16), and a panic for any other name.
    fn string_method(&mut self, s: &str, name: &str, arg: &Value<'a>, span: Span) -> Eval<'a> {
        Ok(match name {
            "compare" => Value::Int(s.cmp(arg.display().as_str()) as i8 as i128, Prim::Int),
            _ => return Err(self.panic(format!("text has no method `{name}`"), span)),
        })
    }
}

impl Interp<'_> {
    /// Shows what was printed now, when output is live (`kavach run`).
    pub(crate) fn show_live(&mut self) {
        if self.tasks.as_ref().is_some_and(|t| t.live) {
            self.flush();
        }
    }
}
