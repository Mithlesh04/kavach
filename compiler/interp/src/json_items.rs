// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.items<T>(source)` (spec 2.12): the items of a JSON array, read
//! from a `Stream<Bytes>` as the stream that gives them is read. The
//! array is cut into items by `kavach_runtime_core::json::Items`, as in
//! native code, and each item is decoded as `json.decode<T>` decodes it.

use crate::calls::Args;
use crate::interp::Interp;
use crate::streams::{Node, Stream};
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Ty;
use kavach_runtime_core::json::{self, Items, ItemsFailed, Limits, expected};
use std::cell::RefCell;
use std::rc::Rc;

/// What is read of the array, and how each item is decoded.
#[derive(Debug)]
pub(crate) struct Reading {
    items: Items,
    ty: Ty,
    limits: Limits,
    ignore: bool,
    /// The `try` or `catch` it was made in (spec 2.22, `files.rs`).
    place: Option<crate::files::ReadPlace>,
}

impl<'a> Interp<'a> {
    /// `json.items<T>(source, limits…)`; `ty` is the call's type,
    /// `Stream<T> ! JsonError`. Nothing is read yet.
    pub(crate) fn json_items(&mut self, args: Args<'a>, ty: Option<Ty>, span: Span) -> Eval<'a> {
        let Some(Ty::Result(stream, _)) = ty else {
            return Ok(Value::Unit);
        };
        let Ty::Builtin("Stream", item) = *stream else {
            return Ok(Value::Unit);
        };
        let names = ["source", "max_depth", "max_bytes", "max_fields", "unknown"];
        let a = crate::json::arrange(args, &names);
        let d = Limits::default();
        let limits = Limits {
            max_depth: crate::json::int_or(&a[1], d.max_depth),
            max_bytes: crate::json::int_or(&a[2], d.max_bytes),
            max_fields: crate::json::int_or(&a[3], d.max_fields),
            comments: false,
        };
        let ignore = !matches!(
            &a[4],
            Some(Value::Variant { name, .. }) if &**name == "Refuse"
        );
        let source = a[0].clone().unwrap_or(Value::Unit);
        let source = self.as_stream(source, span)?;
        let reading = Reading {
            items: Items::new(limits.max_bytes),
            ty: item.into_iter().next().unwrap_or(Ty::Error),
            limits,
            ignore,
            place: self.opened_place(),
        };
        let node = Node::JsonItems(source, Box::new(reading));
        Ok(Value::Stream(Rc::new(RefCell::new(node))))
    }

    /// The next item of `json.items` stream `s`, or `None` at the
    /// array's end. Text that isn't one array, or an item that isn't a
    /// `T`, fails as a failed read of a stream does (spec 2.22): at the
    /// `try` or `catch` it was made in while that is worked out, else a
    /// panic.
    pub(crate) fn next_json_item(
        &mut self,
        s: &Stream<'a>,
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        loop {
            let (got, done, source) = match &mut *s.borrow_mut() {
                Node::JsonItems(source, r) => (r.items.next_item(), r.items.done(), source.clone()),
                _ => return Ok(None),
            };
            let failed = match got {
                Ok(Some(text)) => match self.json_item_value(s, &text) {
                    Err(Flow::Fail(e)) => e,
                    other => return other.map(Some),
                },
                Ok(None) if done => return Ok(None),
                Ok(None) => {
                    let piece = self.pull(&source, span)?;
                    if let Node::JsonItems(_, r) = &mut *s.borrow_mut() {
                        match piece {
                            Some(Value::Bytes(b)) => r.items.feed(&b),
                            _ => r.items.end(),
                        }
                    }
                    continue;
                }
                Err(ItemsFailed::NotArray) => {
                    self.invalid(&[(String::new(), expected::ARRAY.to_string())])
                }
                Err(ItemsFailed::Json(e)) => self.json_error(e),
            };
            let place = match &*s.borrow() {
                Node::JsonItems(_, r) => r.place,
                _ => None,
            };
            if self.place_open(place) {
                self.leaving = false;
                return Err(Flow::Fail(failed));
            }
            let shown = failed.display();
            return Err(self.panic(format!("can't read the JSON array: {shown}"), span));
        }
    }

    /// The item whose text is `text`, decoded as `json.decode` decodes.
    fn json_item_value(&mut self, s: &Stream<'a>, text: &str) -> Eval<'a> {
        let (ty, limits, ignore) = match &*s.borrow() {
            Node::JsonItems(_, r) => (r.ty.clone(), r.limits, r.ignore),
            _ => return Ok(Value::Unit),
        };
        let tree = json::parse(text, &limits).map_err(|e| Flow::Fail(self.json_error(e)))?;
        self.decode_tree(&tree, &ty, ignore)
    }
}
