// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.items<T>(source)` in native code (spec 2.12): a stream that
//! reads the JSON array in a stream of `Bytes` as it is read itself. The
//! array is cut into items by `kavach_runtime_core::json::Items`, as in
//! the interpreter, and each item is decoded as `json.decode<T>` decodes
//! text (`rt_json_decode.rs`), so only one item is in memory.

use crate::heap::{obj, release, slots};
use crate::rc::retain;
use crate::rt::{panic_with, type_code, type_of};
use crate::rt_streams::Pull;
use crate::shapes::{first_of, shape};
use kavach_kir::{RtOp, Shape};
use kavach_runtime_core::json::{Items, ItemsFailed, expected};

/// `json.items<T>(a, b, c)`, all owned: a stream of type `code` of the
/// items of the array in stream `a`, decoded given the limits `b` and
/// templates `c` as `JsonDecode` takes them.
pub fn items(a: i64, b: i64, c: i64, code: i64) -> i64 {
    // Each item may be up to `max_bytes` long, the second limit.
    let max_bytes = slots(b)
        .get(1)
        .map_or(usize::MAX, |n| usize::try_from(*n as i64).unwrap_or(0));
    let pull = Pull {
        next: item,
        held: vec![a, b],
        state: Box::new((Items::new(max_bytes), Templates(c))),
    };
    crate::rt_streams::new_pull(pull, code)
}

/// The defaults each item is decoded with, let go of with the stream.
struct Templates(i64);

impl Drop for Templates {
    fn drop(&mut self) {
        crate::rc::unmade(|| release(self.0));
    }
}

/// The next item, an optional of type `code`. Text that isn't one array,
/// or an item that isn't a `T`, fails as a failed read of a stream does
/// (spec 2.22): 0 with the `JsonError` set when `fails`, else a panic.
fn item(p: &mut Pull, code: i64, line: i32, fails: bool) -> i64 {
    let (source, limits) = (p.held[0], p.held[1]);
    let Shape::Optional(held) = shape(type_of(code)) else {
        return 0;
    };
    let t = crate::rt_streams::held_alone(code).map_or(*held, |(_, item)| item);
    let (items, Templates(templates)) =
        (p.state.downcast_mut::<(Items, Templates)>()).expect("`json.items` keeps its array");
    let templates = *templates;
    let failed = loop {
        match items.next_item() {
            Ok(Some(text)) => {
                let text = crate::shapes::new_str(text, first_of(&Shape::Str));
                retain(limits);
                retain(templates);
                let op = RtOp::JsonDecode;
                let v = crate::rt_json_decode::decode_op(op, text, limits, templates, type_code(t));
                let error = crate::rt_errors::kv_take_error();
                if error != 0 {
                    break error;
                }
                return crate::rt_streams::given(Some(v), code);
            }
            Ok(None) if items.done() => return 0,
            Ok(None) => {
                let bytes = first_of(&Shape::Bytes);
                let wanted = type_code(first_of(&Shape::Optional(bytes)));
                retain(source);
                match crate::rt_files::next(source, wanted, false, line) {
                    0 => items.end(),
                    piece => {
                        crate::rt_bytes::with_bytes(piece, |b| items.feed(b));
                        release(piece);
                    }
                }
            }
            Err(ItemsFailed::NotArray) => {
                break crate::rt_json::invalid(&[(String::new(), expected::ARRAY.to_string())]);
            }
            Err(ItemsFailed::Json(e)) => break crate::rt_json::error(e),
        }
    };
    if fails {
        crate::rt_errors::set_error(failed);
        return 0;
    }
    let shown = crate::display::display(failed, obj(failed).ty(), true);
    panic_with(&format!("can't read the JSON array: {shown}"), line)
}
