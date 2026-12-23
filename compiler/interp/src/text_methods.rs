// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods the catalog gives an op (decision 0168,
//! `kavach_kir::catalog`), carried out by op as native code carries them
//! out: text (spec 14.2), with `kavach_runtime_core::text_methods` for
//! the methods that came from `std.text`, a `Char`'s kind checks, and
//! dicts and sets, `Shared` and `Weak`, and tasks and channels (their
//! waits in `task_waits.rs` and `channels.rs`); `Bytes` are in `bytes.rs`,
//! lists in `more_methods.rs`, numbers in `numbers.rs`.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_kir::RtOp;
use kavach_runtime_core::text_methods as tm;
use std::rc::Rc;

/// The op the catalog has for built-in `name` of `recv`, if it has one.
pub(crate) fn catalog_op(recv: &Value<'_>, name: &str) -> Option<RtOp> {
    let recv = match recv {
        Value::Str(_) => "String",
        Value::Char(_) => "Char",
        Value::Bytes(_) => "Bytes",
        Value::Map(_) => "Map",
        Value::Set(_) => "Set",
        // A ring is a list with a limit (spec 2.2).
        Value::List(_) => {
            return kavach_kir::catalog::op("List", name)
                .or_else(|| kavach_kir::catalog::op("Ring", name));
        }
        Value::Float(_) => "Float",
        Value::Float32(_) => "Float32",
        Value::Decimal(_) | Value::BigDecimal(_) => "Decimal",
        Value::Shared(_) => "Shared",
        Value::Weak(_) => "Weak",
        Value::Task(_) => "Task",
        Value::Tasks(_) => "Tasks",
        // A channel's sending end, and its receiving end (spec 9.4).
        Value::Channel(_, None) => "Sender",
        Value::Channel(_, Some(_)) => "Receiver",
        _ => return None,
    };
    kavach_kir::catalog::op(recv, name)
}

impl<'a> Interp<'a> {
    /// `recv.name(args)`, carried out by `op`.
    pub(crate) fn catalog_call(
        &mut self,
        op: RtOp,
        recv: &Value<'a>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        match recv {
            Value::Char(c) => {
                let check = tm::CHAR_CHECKS.iter().position(|n| *n == name);
                Ok(Value::Bool(tm::char_check(*c, check.unwrap_or(0))))
            }
            Value::Str(s) => self.text_op(op, &s.clone(), name, args, span),
            Value::Bytes(b) => self.bytes_op(op, &b.clone(), name, args, span),
            Value::List(items) => self.list_op(op, &items.clone(), name, args, span),
            Value::Float(_) | Value::Float32(_) | Value::Decimal(_) | Value::BigDecimal(_) => {
                self.number_op(op, recv, name, args, span)
            }
            // A back-link that doesn't keep its `Shared` alive (spec 6.2).
            Value::Shared(cell) if op == RtOp::SharedGet => Ok(cell.borrow().clone()),
            Value::Shared(cell) if op == RtOp::WeakMake => Ok(Value::Weak(Rc::downgrade(cell))),
            Value::Weak(cell) if op == RtOp::WeakShared => {
                Ok(cell.upgrade().map_or(Value::None, Value::Shared))
            }
            // `task.wait()` (spec 9.1), and `task.cancel()` (9.6): it
            // stops at once, even while it only computes.
            Value::Task(t) if op == RtOp::TaskWait => self.wait_task(t, None, span),
            // `tasks.spawn(x)` (spec 9.2): the task `spawn x` started.
            Value::Tasks(owner) if op == RtOp::TasksAdopt => {
                Ok(self.adopt(owner, args.first().cloned().unwrap_or(Value::Unit)))
            }
            Value::Task(t) if op == RtOp::TaskCancel => {
                // A task that has ended is left as it is (decision 0075).
                if let Some(tasks) = &self.tasks
                    && tasks.sched.cancel_now(t.id)
                {
                    let relaxed = std::sync::atomic::Ordering::Relaxed;
                    t.unread.called_off.store(true, relaxed);
                }
                Ok(Value::Unit)
            }
            // Channels (spec 9.4).
            Value::Channel(c, _) => {
                let arg = args.first().cloned().unwrap_or(Value::Unit);
                match op {
                    RtOp::ChanPut => self.channel_put(c, arg, None, span),
                    RtOp::ChanTryPut => Ok(Value::Bool(self.channel_try_put(c, arg, span)?)),
                    RtOp::ChanClose => self.channel_close(c),
                    RtOp::ChanTake => self.channel_take(c, None, span),
                    RtOp::ChanTryTake => Ok(self.channel_try_take(c)),
                    _ => Err(self.panic(format!("no method `{name}` here"), span)),
                }
            }
            // A set is a dict whose values are nothing.
            Value::Map(m) | Value::Set(m) => {
                let arg = args.first().cloned().unwrap_or(Value::Unit);
                let list = |xs: Vec<Value<'a>>| Value::List(Rc::new(xs.into()));
                Ok(match op {
                    RtOp::MapLen => Value::Int(m.len() as i128, Prim::Int),
                    RtOp::MapIsEmpty => Value::Bool(m.is_empty()),
                    RtOp::MapIsFull => Value::Bool(m.is_full()),
                    RtOp::MapGet => m.get(&arg).cloned().unwrap_or(Value::None),
                    RtOp::MapContains => Value::Bool(m.get(&arg).is_some()),
                    RtOp::MapKeys => list(m.entries.iter().map(|(k, _)| k.clone()).collect()),
                    RtOp::MapValues => list(m.entries.iter().map(|(_, v)| v.clone()).collect()),
                    _ => return Err(self.panic(format!("no method `{name}` here"), span)),
                })
            }
            other => Err(self.panic(format!("{} has no method `{name}`", other.display()), span)),
        }
    }

    fn text_op(
        &mut self,
        op: RtOp,
        s: &str,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let text = |i: usize| args.get(i).map(Value::display).unwrap_or_default();
        // Text given as text, and nothing else.
        let given = |i: usize| match args.get(i) {
            Some(Value::Str(t)) => t.to_string(),
            _ => String::new(),
        };
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n,
            _ => 0,
        };
        let number = |n: usize| Value::Int(n as i128, Prim::Int);
        Ok(match op {
            RtOp::StrLen => number(s.chars().count()),
            RtOp::StrIsEmpty => Value::Bool(s.is_empty()),
            RtOp::StrUpper => self.str_value(&s.to_uppercase()),
            RtOp::StrLower => self.str_value(&s.to_lowercase()),
            RtOp::StrTrim => self.str_value(s.trim()),
            RtOp::StrContains => Value::Bool(
                kavach_runtime_core::files::find_bytes(s.as_bytes(), text(0).as_bytes()).is_some(),
            ),
            RtOp::StrStartsWith => Value::Bool(s.starts_with(&text(0))),
            RtOp::StrEndsWith => Value::Bool(s.ends_with(&text(0))),
            RtOp::StrSplit => {
                let sep = text(0);
                if sep.is_empty() {
                    return Err(self.panic("`split(\"\")` has no separator to split at: use `chars()` for the characters (spec 14.2)", span));
                }
                Value::List(Rc::new(s.split(&sep).map(|p| self.str_value(p)).collect()))
            }
            RtOp::StrRepeat => match args.first() {
                Some(Value::Int(n, _)) => {
                    let n = usize::try_from(*n).unwrap_or(0);
                    // Big text costs time: one step of the test budget per
                    // kilobyte (spec 11.9).
                    if self.step_limit.is_some() {
                        let kilobytes = s.len().saturating_mul(n) / 1024;
                        self.steps = self.steps.saturating_add(kilobytes as u64);
                        self.step(span)?;
                    }
                    // Past 1 GB, a `MemoryError` (spec 5.10).
                    match kavach_runtime_core::repeat(s, n) {
                        Ok(text) => self.str_value(&text),
                        Err(why) => return Err(Flow::Fail(Value::BuiltinError(why.into()))),
                    }
                }
                _ => self.str_value(""),
            },
            RtOp::StrBytes => Value::Bytes(s.as_bytes().to_vec().into()),
            RtOp::StrReplace if given(0).is_empty() => {
                return Err(self.panic(tm::REPLACE_NOTHING, span));
            }
            RtOp::StrReplace => self.str_value(&s.replace(&given(0), &given(1))),
            RtOp::StrLines => Value::List(Rc::new(s.lines().map(|l| self.str_value(l)).collect())),
            RtOp::StrChars => Value::List(Rc::new(s.chars().map(Value::Char).collect())),
            RtOp::StrIndexOf => self.index_of(s, &text(0)),
            RtOp::TextTrimStart => self.str_value(s.trim_start()),
            RtOp::TextTrimEnd => self.str_value(s.trim_end()),
            RtOp::TextCapitalize => self.str_value(&tm::capitalize(s)),
            RtOp::TextTitle => self.str_value(&tm::title(s)),
            RtOp::TextIsBlank => Value::Bool(tm::is_blank(s)),
            RtOp::TextWords => {
                let all = tm::words(s)
                    .into_iter()
                    .map(|w| self.str_value(w))
                    .collect();
                Value::List(Rc::new(all))
            }
            RtOp::TextLastIndexOf => match tm::last_index_of(s, &text(0)) {
                Some(at) => number(at),
                None => Value::None,
            },
            RtOp::TextCount => number(tm::count(s, &text(0))),
            RtOp::TextRemovePrefix => self.str_value(tm::remove_prefix(s, &text(0))),
            RtOp::TextRemoveSuffix => self.str_value(tm::remove_suffix(s, &text(0))),
            RtOp::TextPadLeft | RtOp::TextPadRight => {
                let width = int(0).max(0);
                if width > i128::from(tm::MOST_WIDTH) {
                    let why = format!("`{name}` takes a width from 0 to {}", tm::MOST_WIDTH);
                    return Err(self.panic(why, span));
                }
                let fill = match args.get(1) {
                    Some(Value::Char(c)) => *c,
                    _ => ' ',
                };
                let left = op == RtOp::TextPadLeft;
                self.str_value(&tm::pad(s, width as usize, fill, left))
            }
            _ => return Err(self.panic(format!("text has no method `{name}`"), span)),
        })
    }

    /// Where `part` first is in `s`, by characters, or `none`.
    pub(crate) fn index_of(&self, s: &str, part: &str) -> Value<'a> {
        match s.find(part) {
            Some(byte) => Value::Int(s[..byte].chars().count() as i128, Prim::Int),
            None => Value::None,
        }
    }
}
