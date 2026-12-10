// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select` (spec 9.10) in native code, as in the interpreter
//! (`compiler/interp/src/select.rs`). Lowering makes it a loop
//! (`lower_tasks/select.rs`): each round tries the arms in order
//! (`ChanSelectTake`, `ChanSelectPut`); when none can go on, it notes the
//! task as a waiter on each channel (`ChanSelectWatch`) and waits once
//! (`ChanSelectWait`). Noting a waiter and looking whether the channel is
//! ready happen under the channel's lock, so no wake-up is lost.
//!
//! The channel that wakes the task takes it off its list of waiters; the
//! others still hold it, and the wait takes it off them. A wake-up that
//! came to this task is owed to the next waiter when the `select` doesn't
//! use it: `ChanSelectEnd` passes it on once the round has chosen, so a
//! task waiting behind keeps its place (spec 9.4).
//!
//! Between a round's ops nothing waits, so no other task runs on this
//! thread: what the round noted can wait in thread-locals.

use super::{ChanObj, Waiter, item_type, one_sender, sent, waiter, wake};
use crate::heap::{Data, release_slot};
use crate::rt::{panic_with, type_of};
use crate::shapes::shape;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_core::tasks::{Stop, many_workers};
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// A channel the `select` waits on, and whether to put into it.
type Watched = (Arc<ChanObj>, bool);

thread_local! {
    /// This round's wait: its number, the channels noted, and whether one
    /// was ready already when it was noted.
    static ROUND: RefCell<(Option<Waiter>, Vec<Watched>, bool)> =
        const { RefCell::new((None, Vec::new(), false)) };
    /// The channels whose wake-up came to this task in its last wait.
    static OWED: RefCell<Vec<Watched>> = const { RefCell::new(Vec::new()) };
}

/// The ops of `select`; `None` for any other.
pub(super) fn op(op: RtOp, a: i64, b: i64, code: i64, line: i32) -> Option<i64> {
    Some(match op {
        RtOp::ChanSelectTake => take(a, code),
        RtOp::ChanSelectPut => i64::from(put(a, b, line)),
        RtOp::ChanSelectWatch => {
            watch(a, b != 0);
            0
        }
        RtOp::ChanSelectLimit => deadline(a, line),
        RtOp::ChanSelectWait => i64::from(wait(a, line)),
        RtOp::ChanSelectEnd => {
            pass_on();
            0
        }
        _ => return None,
    })
}

fn chan(c: i64) -> Arc<ChanObj> {
    match &*crate::heap::data(c).borrow() {
        Data::Channel(c) => Arc::clone(c),
        Data::Receiver(r) => Arc::clone(r.chan()),
        _ => unreachable!("a channel object"),
    }
}

/// A value now, as `Taken.Item(v)`, or `Taken.Closed` when the channel is
/// closed and empty, in an optional of type `code`; `none` when neither.
fn take(c: i64, code: i64) -> i64 {
    let ch = chan(c);
    let many = many_workers();
    let got = match &ch.ring {
        Some(ring) => one_sender::poll(&ch, ring, many),
        None => {
            let (got, putter) = {
                let mut st = ch.lock();
                let v = st.values.pop_front();
                let p = v.and_then(|_| st.putter_to_wake(ch.capacity, many));
                (v.map(Some).or(st.closed.then_some(None)), p)
            };
            putter.into_iter().for_each(|w| wake(many, w));
            got
        }
    };
    let Some(got) = got else { return 0 };
    let taken = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => type_of(code),
    };
    let v = match got {
        Some(v) => crate::rt_json::new_variant(taken, "Item", &[v]),
        None => crate::rt_json::new_variant(taken, "Closed", &[]),
    };
    crate::rt_data::optional(Some(v), code)
}

/// Puts `value` (owned) when there is room, and says whether it did; a
/// value that didn't go in is let go. A closed channel, or one whose
/// receivers are all gone, panics, as `put` does (spec 9.4).
fn put(c: i64, value: i64, line: i32) -> bool {
    let ch = chan(c);
    let item = item_type(c);
    let many = many_workers();
    let gone = ch.receivers.load(Ordering::Acquire) == 0;
    if let Some(ring) = &ch.ring {
        return match one_sender::poll_put(&ch, ring, value, item, many) {
            Err(what) => refuse(what, line),
            Ok(done) => done,
        };
    }
    let value = sent(value, item, many);
    let me = crate::rt_tasks::me();
    let (done, taker, putter) = {
        let mut st = ch.lock();
        if st.closed || gone {
            let what = if st.closed { CLOSED } else { GONE };
            drop(st);
            release_slot(value as i64, item);
            refuse(what, line);
        }
        if st.woken == Some(me) {
            st.woken = None;
        }
        if st.values.len() < ch.capacity {
            st.values.push_back(value);
            let next = if many {
                st.putter_to_wake(ch.capacity, many)
            } else {
                None
            };
            (true, st.takers.pop_front(), next)
        } else {
            (false, None, None)
        }
    };
    taker.into_iter().chain(putter).for_each(|w| wake(many, w));
    if !done {
        release_slot(value as i64, item);
    }
    done
}

pub(super) const CLOSED: &str = "`put` into a closed channel";
pub(super) const GONE: &str = "`put` into a channel whose receivers are all gone";
pub(super) const SECOND: &str =
    "`put` from a second task into a channel made with `one_sender: true`";

/// A `put` arm that can't go on ever: the wake-ups owed go on, then the
/// task panics.
fn refuse(what: &str, line: i32) -> ! {
    pass_on();
    panic_with(what, line)
}

/// Notes this task as waiting on `c`, to take or to `put`, and whether
/// the channel is ready already.
fn watch(c: i64, put: bool) {
    let ch = chan(c);
    let many = many_workers();
    let me = ROUND.with_borrow_mut(|r| *r.0.get_or_insert_with(|| waiter(many)));
    let ready = match &ch.ring {
        Some(ring) => one_sender::watch(&ch, ring, me, put),
        None => {
            let mut st = ch.lock();
            let gone = ch.receivers.load(Ordering::Acquire) == 0;
            if put {
                st.putters.push_back(me);
                st.closed || gone || st.values.len() < ch.capacity
            } else {
                st.takers.push_back(me);
                st.closed || !st.values.is_empty()
            }
        }
    };
    ROUND.with_borrow_mut(|r| {
        r.1.push((ch, put));
        r.2 |= ready;
    });
}

/// When `after d` ends: `ms` milliseconds from now, as a time since the
/// program's start in nanoseconds. In a durable handler its end is
/// journaled, as `.timeout`'s is (decision 0062).
fn deadline(ms: i64, line: i32) -> i64 {
    let at = crate::rt_tasks::limit(ms, line).map_or_else(Instant::now, |(at, _)| at);
    at.saturating_duration_since(*epoch()).as_nanos() as i64
}

fn epoch() -> &'static Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now)
}

/// Waits until a channel noted wakes this task, or `deadline` passes (-1:
/// no deadline). Gives whether the time came. A cancel ends it too: then
/// the task is on its way out.
fn wait(deadline: i64, line: i32) -> bool {
    pass_on();
    let (round, watched, ready) = ROUND.take();
    let at = (deadline >= 0).then(|| *epoch() + Duration::from_nanos(deadline as u64));
    let me = round.map_or_else(crate::rt_tasks::me, |w| w.0);
    let waited = if ready {
        Ok(())
    } else if at.is_some_and(|at| at <= Instant::now()) {
        Err(Stop::TimedOut)
    } else {
        let sched = crate::rt_tasks::scheduler();
        match at {
            Some(at) => sched.park_until(me, at),
            None => sched.park(me),
        }
    };
    let owed: Vec<Watched> = watched
        .into_iter()
        .filter(|(ch, put)| forget(ch, *put, me))
        .collect();
    OWED.set(owed);
    // Back from waiting: the stack's limit is this task's again.
    let timed_out = matches!(waited, Err(Stop::TimedOut));
    match waited {
        Ok(()) | Err(Stop::TimedOut) => {
            crate::rt_waits::resumed(Ok(()), None, line);
            timed_out
        }
        Err(stop) => {
            pass_on();
            crate::rt_waits::resumed(Err(stop), None, line);
            false
        }
    }
}

/// Takes this task off the waiters of `ch`. Whether a wake-up had come to
/// it from there: then it was no longer on the list.
fn forget(ch: &ChanObj, put: bool, me: kavach_runtime_core::tasks::TaskId) -> bool {
    if let Some(ring) = &ch.ring {
        return one_sender::forget_select(ch, ring, me, put);
    }
    let mut st = ch.lock();
    if put && st.woken == Some(me) {
        st.woken = None;
        st.putters.retain(|w| w.0 != me);
        return true;
    }
    let list = if put { &mut st.putters } else { &mut st.takers };
    let before = list.len();
    list.retain(|w| w.0 != me);
    list.len() == before
}

/// Passes each wake-up owed on to the next task waiting, when what woke
/// this one is still there: a value to take, or room to put.
fn pass_on() {
    let many = many_workers();
    for (ch, put) in OWED.take() {
        if let Some(ring) = &ch.ring {
            one_sender::pass_on(&ch, ring, put);
            continue;
        }
        let next = {
            let mut st = ch.lock();
            match put {
                true => st.putter_to_wake(ch.capacity, many),
                false if !st.values.is_empty() => st.takers.pop_front(),
                false => None,
            }
        };
        next.into_iter().for_each(|w| wake(many, w));
    }
}
