// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list, a range or a receiver given where a stream is expected (spec
//! 2.22), as the interpreter has it (`compiler/interp/src/streams.rs`): a
//! list or a range becomes a cursor over it, with no copy, and the next
//! item of a stream (`ReaderNext`) reads it. A receiver is read as a
//! `for` over it is. A stream's steps are loops lowering makes
//! (`compiler/lower/src/lower_streams.rs`).

use crate::heap::{Data, alloc, data, obj, release, slots};
use crate::rt::type_of;
use crate::shapes::{item_owned, len_of, shape};
use kavach_kir::{RtOp, Shape};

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
/// it is a cursor or a receiver; `None` for a file's reader.
pub fn next(r: i64, code: i64, line: i32) -> Option<i64> {
    if matches!(&*data(r).borrow(), Data::Receiver(_)) {
        let take = |op, r| crate::rt_channels::chan_op(op, r, 0, 0, code, line);
        let v = take(RtOp::ChanTakeValue, r);
        let ended = take(RtOp::ChanEnded, 0) != 0;
        return Some(crate::rt_data::optional((!ended).then_some(v), code));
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
