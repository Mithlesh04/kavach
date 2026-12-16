// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `send.try_put(v)` and `receive.try_take()` (spec 9.4), which never wait,
//! as in the interpreter (`compiler/interp/src/channels.rs`): a value goes
//! in if there is room, and the next one comes out if one is there.

use super::{item_type, sent, wake, with};
use crate::heap::release_slot;
use kavach_runtime_core::tasks::many_workers;
use std::sync::atomic::Ordering;

/// `send.try_put(v)` (spec 9.4): `value` goes in only when the channel is
/// open and has room; never waits. Whether it went in.
pub(super) fn try_put(chan: i64, value: i64) -> bool {
    let item = item_type(chan);
    let many = many_workers();
    let value = sent(value, item, many);
    let (done, taker, putter) = with(chan, |c| {
        let mut st = c.lock();
        let gone = c.receivers.load(Ordering::Acquire) == 0;
        if st.closed || gone || st.values.len() >= c.capacity {
            return (false, None, None);
        }
        st.values.push_back(value);
        let next = if many {
            st.putter_to_wake(c.capacity, many)
        } else {
            None
        };
        (true, st.takers.pop_front(), next)
    });
    taker.into_iter().chain(putter).for_each(|w| wake(many, w));
    if !done {
        release_slot(value as i64, item);
    }
    done
}

/// The next value as an optional of type `code`, or `none` (0) when the
/// channel is empty, or closed and empty. A putter waiting for room wakes.
pub(super) fn try_take(chan: i64, code: i64) -> i64 {
    let many = many_workers();
    let (value, putter) = with(chan, |c| {
        let mut st = c.lock();
        let v = st.values.pop_front();
        let p = v.and_then(|_| st.putter_to_wake(c.capacity, many));
        (v, p)
    });
    if let Some(w) = putter {
        wake(many, w);
    }
    optional(chan, value, code)
}

/// The value taken from `chan`, if any, as an optional of type `code`.
pub(super) fn optional(chan: i64, value: Option<u64>, code: i64) -> i64 {
    crate::rt_data::optional_item(value.map(|v| v as i64), item_type(chan), code)
}
