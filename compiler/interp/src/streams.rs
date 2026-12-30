// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Streams (spec 2.22, decision 0177): a source read one item at a time.
//! Each step (`map`, `filter`, `flat_map`, `enumerate`) is a node that
//! pulls from the one before it, so each item goes through every step
//! before the next is read. A list, a range or a receiver given where a
//! stream is expected is read the same way, with no copy.

use crate::interp::Interp;
use crate::items::Items;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::{Prim, STREAM_READS};
use kavach_runtime_core::slices::Part;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) type Stream<'a> = Rc<RefCell<Node<'a>>>;

/// A stream: its source, or a step over another stream.
#[derive(Debug)]
pub(crate) enum Node<'a> {
    /// A list, and the place of its next item.
    List(Rc<Items<'a>>, usize),
    /// The next number, the end (excluded) and their type.
    Range(i128, i128, Prim),
    Receiver(crate::channels::Channel<'a>),
    Reader(crate::files::Shared),
    /// A step: the stream it reads, its function and its call.
    Map(Stream<'a>, Value<'a>, At),
    Filter(Stream<'a>, Value<'a>, At),
    /// The items left of the list the function gave last.
    FlatMap(Stream<'a>, Value<'a>, At, Option<(Rc<Items<'a>>, usize)>),
    /// The number of the next item.
    Enumerate(Stream<'a>, i128),
    /// A slice (spec 2.22): the place of the next item read, the place of
    /// the next one given, where it ends and its step.
    Slice(Stream<'a>, [i64; 4]),
    /// A stream whose items a function gives, until it gives `none`
    /// (`r.body_chunks()`, spec 14.11).
    #[cfg_attr(not(feature = "system"), allow(dead_code))]
    Pull(Value<'a>, Span),
    /// The items of a JSON array read from a stream of its bytes
    /// (`json.items`, spec 2.12; `json_items.rs`).
    JsonItems(Stream<'a>, Box<crate::json_items::Reading>),
}

/// Where a step is written: its call, and the `try` or `catch` its
/// function's error goes to (`Interp::step_failed`).
type At = (Span, Option<crate::files::ReadPlace>);

type Pulled<'a> = Result<Option<Value<'a>>, Flow<'a>>;

/// A step that calls its function on each item it reads.
enum Step {
    Map,
    Filter,
    FlatMap,
}

impl<'a> Interp<'a> {
    /// `v` read as a stream: a stream itself, or a list, a range, a
    /// receiver or a file's reader given where one is expected.
    pub(crate) fn as_stream(&mut self, v: Value<'a>, span: Span) -> Result<Stream<'a>, Flow<'a>> {
        let node = match v {
            Value::Stream(s) => return Ok(s),
            Value::List(xs) => Node::List(xs, 0),
            Value::Range(r) => Node::Range(r.0, r.1, r.2),
            Value::Channel(c, Some(_)) => Node::Receiver(c),
            Value::Reader(r) => Node::Reader(r),
            other => return Err(self.panic(format!("{} is not a stream", other.display()), span)),
        };
        Ok(Rc::new(RefCell::new(node)))
    }

    /// The next item of stream `s`, or `None` at its end, read by the
    /// code at `span`: a panic of a step lists that line as one of the
    /// calls that led to it (spec 5.6).
    pub(crate) fn pull(&mut self, s: &Stream<'a>, span: Span) -> Pulled<'a> {
        self.noted(span, |me| me.pull_item(s, span))
    }

    /// What `read` gives; a panic in it came through a call at `at`.
    fn noted(&mut self, at: Span, read: impl FnOnce(&mut Self) -> Pulled<'a>) -> Pulled<'a> {
        let got = read(self);
        if let Err(Flow::Panic(..)) = &got {
            self.note_reading(at);
        }
        got
    }

    /// `pull`, by a step or by the code that reads.
    fn pull_item(&mut self, s: &Stream<'a>, span: Span) -> Pulled<'a> {
        loop {
            let mut node = s.borrow_mut();
            let (step, inner, f, at) = match &mut *node {
                Node::List(xs, i) => {
                    let item = xs.get(*i).cloned();
                    *i += 1;
                    return Ok(item);
                }
                Node::Range(a, b, k) if *a < *b => {
                    *a += 1;
                    return Ok(Some(Value::Int(*a - 1, *k)));
                }
                Node::Range(..) => return Ok(None),
                Node::Receiver(c) => {
                    let c = c.clone();
                    drop(node);
                    return self.channel_next(&c, None, span);
                }
                Node::Reader(r) => {
                    let r = r.clone();
                    drop(node);
                    return self.reader_next(&r, None, span);
                }
                Node::Pull(f, at) => {
                    let (f, at) = (f.clone(), *at);
                    drop(node);
                    return match self.call_value(f, Vec::new(), at)? {
                        Value::None => Ok(None),
                        item => Ok(Some(item)),
                    };
                }
                Node::JsonItems(..) => {
                    drop(node);
                    return self.next_json_item(s, span);
                }
                Node::Enumerate(inner, n) => {
                    let (inner, k) = (inner.clone(), *n);
                    *n += 1;
                    drop(node);
                    let pair = |x| Value::Tuple(vec![Value::Int(k, Prim::Int), x]);
                    return Ok(self.pull_item(&inner, span)?.map(pair));
                }
                Node::Slice(_, [_, wanted, end, _]) if *wanted >= *end => return Ok(None),
                Node::Slice(inner, [at, wanted, end, step]) => {
                    let (inner, skip) = (inner.clone(), *wanted - *at);
                    *at = *wanted + 1;
                    *wanted = wanted.saturating_add(*step).min(*end);
                    drop(node);
                    for _ in 0..skip {
                        if self.pull_item(&inner, span)?.is_none() {
                            return Ok(None);
                        }
                    }
                    return self.pull_item(&inner, span);
                }
                Node::FlatMap(_, _, _, Some((xs, i))) if *i < xs.len() => {
                    *i += 1;
                    return Ok(Some(xs[*i - 1].clone()));
                }
                Node::Map(inner, f, at) => (Step::Map, inner.clone(), f.clone(), *at),
                Node::Filter(inner, f, at) => (Step::Filter, inner.clone(), f.clone(), *at),
                Node::FlatMap(inner, f, at, cur) => {
                    *cur = None;
                    (Step::FlatMap, inner.clone(), f.clone(), *at)
                }
            };
            drop(node);
            // The step reads the stream before it, on the line where its
            // own chain is written.
            let Some(x) = self.noted(at.0, |me| me.pull_item(&inner, at.0))? else {
                return Ok(None);
            };
            // A `filter` gives the item itself, so it keeps one.
            let (given, kept) = match step {
                Step::Filter => (x.clone(), Some(x)),
                _ => (x, None),
            };
            let made = match self.call_value(f, vec![given], at.0) {
                Err(Flow::Fail(e)) => return Err(self.step_failed(e, at.1, at.0)),
                made => made?,
            };
            match step {
                Step::Map => return Ok(Some(made)),
                Step::Filter => {
                    if made == Value::Bool(true) {
                        return Ok(kept);
                    }
                }
                Step::FlatMap => match made {
                    Value::List(xs) => {
                        if let Node::FlatMap(.., cur) = &mut *s.borrow_mut() {
                            *cur = Some((xs, 0));
                        }
                    }
                    other => return Ok(Some(other)),
                },
            }
        }
    }

    /// `recv[part]` on a stream (spec 2.22).
    pub(crate) fn stream_slice(&mut self, recv: Value<'a>, part: &Part, span: Span) -> Eval<'a> {
        let s = self.as_stream(recv, span)?;
        let (start, end, step) = part.of_stream().map_err(|m| self.panic(m, span))?;
        let node = Node::Slice(s, [0, start, end, step]);
        Ok(Value::Stream(Rc::new(RefCell::new(node))))
    }

    /// `recv.name(args)` on a stream (spec 2.22): a step gives a new
    /// stream; any other method reads it.
    pub(crate) fn stream_method(
        &mut self,
        recv: Value<'a>,
        name: &str,
        args: Vec<Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        let s = self.as_stream(recv, span)?;
        let f = args.first().cloned().unwrap_or(Value::Unit);
        let at = (span, self.opened_place());
        let node = match name {
            "map" => Node::Map(s, f, at),
            "filter" => Node::Filter(s, f, at),
            "flat_map" => Node::FlatMap(s, f, at, None),
            "enumerate" => Node::Enumerate(s, 0),
            "contains" | "index_of" => {
                let mut i = 0;
                while let Some(x) = self.pull(&s, span)? {
                    if x == f {
                        let found = if name == "contains" {
                            Value::Bool(true)
                        } else {
                            Value::Int(i, Prim::Int)
                        };
                        return Ok(found);
                    }
                    i += 1;
                }
                return Ok(if name == "contains" {
                    Value::Bool(false)
                } else {
                    Value::None
                });
            }
            // The best item so far, picked from it and the next as the
            // list's method picks from two: a tie keeps the first.
            "min" | "max" => {
                let mut best = Value::None;
                while let Some(x) = self.pull(&s, span)? {
                    best = match best {
                        Value::None => x,
                        Value::Int(b, k) if matches!(x, Value::Int(..)) => match x {
                            Value::Int(n, _) if (n < b) == (name == "min") && n != b => x,
                            _ => Value::Int(b, k),
                        },
                        b => {
                            let two = Value::List(Rc::new(Items::new(vec![b, x])));
                            self.builtin_method(two, name, Vec::new(), span)?
                        }
                    };
                }
                return Ok(best);
            }
            // Its text holds every item anyway.
            "join" => {
                let all = self.stream_end(None, (Value::Unit, Value::Unit), span, &s)?;
                return self.builtin_method(all, name, args, span);
            }
            _ => {
                let end = STREAM_READS
                    .iter()
                    .find(|n| **n == name && **n != "to_list");
                // `fold(start, f)`: the function comes second.
                let (f, from) = match args.get(1) {
                    Some(g) => (g.clone(), f),
                    None => (f, Value::Unit),
                };
                return self.stream_end(end.copied(), (f, from), span, &s);
            }
        };
        Ok(Value::Stream(Rc::new(RefCell::new(node))))
    }
}
