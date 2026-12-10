// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list, a range or a receiver given where a stream is expected (spec
//! 2.22), as the interpreter has it (`compiler/interp/src/streams.rs`): a
//! list or a range becomes a cursor over it, with no copy, and the next
//! item of a stream (`ReaderNext`) reads it. A receiver is read as a
//! `for` over it is. A stream's steps are loops lowering makes
//! (`compiler/lower/src/lower_streams.rs`). A stream the runtime makes,
//! such as a function's (`from_fn`) or `json.items`'s
//! (`rt_json_items.rs`), is a [`Pull`].

use crate::heap::{Data, alloc, data, obj, release, slots};
use crate::rt::type_of;
use crate::shapes::{item_owned, len_of, shape};
use kavach_kir::{RtOp, Shape};

/// A stream the runtime makes: `next` gives its next item, an optional
/// of type `code`, from what it holds and keeps. When its `fails` is
/// set, a failed read is 0 with the error set (spec 2.22), else a panic.
pub struct Pull {
    pub next: fn(&mut Pull, i64, i32, bool) -> i64,
    /// The objects it holds, released with it.
    pub held: Vec<i64>,
    /// What it keeps between items.
    pub state: Box<dyn std::any::Any + Send>,
}

impl Drop for Pull {
    fn drop(&mut self) {
        self.held.iter().for_each(|h| release(*h));
    }
}

/// `pull` as a stream object of type `code`.
pub(crate) fn new_pull(pull: Pull, code: i64) -> i64 {
    let shared = std::sync::Arc::new(std::sync::Mutex::new(pull));
    alloc(type_of(code), Data::Pull(shared))
}

/// `net.pieces_id(next)` (`r.body_chunks()`, spec 14.11): a stream of
/// type `code` whose items closure `f` (owned) gives, until it gives
/// `none`.
pub fn from_fn(f: i64, code: i64) -> i64 {
    fn call(p: &mut Pull, _code: i64, _line: i32, _fails: bool) -> i64 {
        let f = p.held[0];
        // SAFETY: the checker types the function given to `net.pieces_id`
        // `fn() -> T?`, which the code generator compiles as
        // `fn(closure) -> T?`, borrowing the closure; `T?` is the item
        // type the stream's `code` names.
        #[allow(unsafe_code)]
        let next: extern "C-unwind" fn(i64) -> i64 = unsafe { crate::shapes::closure_fn(f) };
        next(f)
    }
    let pull = Pull {
        next: call,
        held: vec![f],
        state: Box::new(()),
    };
    new_pull(pull, code)
}

/// `x` (owned) as a stream of type `code`.
pub fn reader_of(x: i64, code: i64) -> i64 {
    let (from, to) = match shape(obj(x).ty()) {
        Shape::List(_) => return alloc(type_of(code), Data::Items(x, 0, len_of(x) as i64)),
        Shape::Record { name, .. } if name == kavach_kir::RANGE => {
            let s = slots(x);
            let (start, end) = (s[0] as i64, s[1] as i64);
            (
                start,
                if s[2] != 0 {
                    end.saturating_add(1)
                } else {
                    end
                },
            )
        }
        // A receiver.
        _ => return x,
    };
    release(x);
    alloc(type_of(code), Data::Items(0, from, to))
}

/// The next item of stream `r` (owned) as an optional of type `code`, when
/// it is a cursor, a receiver or a [`Pull`]; `None` for a file's reader.
/// `fails` as a [`Pull`]'s.
pub fn next(r: i64, code: i64, fails: bool, line: i32) -> Option<i64> {
    if matches!(&*data(r).borrow(), Data::Receiver(_)) {
        let take = |op, r| crate::rt_channels::chan_op(op, r, 0, 0, code, line);
        let v = take(RtOp::ChanTakeValue, r);
        let ended = take(RtOp::ChanEnded, 0) != 0;
        return Some(crate::rt_data::optional((!ended).then_some(v), code));
    }
    let pull = match &*data(r).borrow() {
        Data::Pull(p) => Some(std::sync::Arc::clone(p)),
        _ => None,
    };
    if let Some(pull) = pull {
        release(r);
        let mut p = pull.lock().unwrap_or_else(|e| e.into_inner());
        let next = p.next;
        return Some(next(&mut p, code, line, fails));
    }
    let item = match &mut *data(r).borrow_mut() {
        Data::Items(_, at, end) if *at >= *end => None,
        Data::Items(0, at, _) => {
            *at += 1;
            Some(*at - 1)
        }
        Data::Items(list, at, _) => {
            *at += 1;
            Some(item_owned(*list, (*at - 1) as usize))
        }
        _ => return None,
    };
    release(r);
    Some(crate::rt_data::optional(item, code))
}
