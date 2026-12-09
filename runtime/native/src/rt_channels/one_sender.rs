// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Channels made with `one_sender: true` (spec 9.4): a ring of slots made
//! with the channel. One task puts, so `tail` has one writer; takers take
//! a slot by moving `head` on with a compare-and-swap. While there are
//! values and room, no lock is taken. Only a task about to wait takes the
//! channel's lock, to note itself in `takers` or `putters`, and the other
//! side takes it to wake that task once `takers` or `putters` (counted
//! here too) says one waits. Each side writes its own counter, then reads
//! the other's, both `SeqCst`, so a value or room made while a task notes
//! itself is seen by one of the two: no wake-up is lost.
//!
//! A value only the sender holds goes across as it is (`send::sole`);
//! any other is copied, as on every channel with several workers.

use super::{ChanObj, Waiter, item_type, taken, waiter, wake};
use crate::heap::{Data, release_slot};
use crate::rt::panic_with;
use crate::rt_tasks::Limit;
use kavach_kir::{RtOp, Type};
use kavach_runtime_core::tasks::many_workers;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, SeqCst};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};

/// The values of a one-sender channel, and who waits for them.
pub struct Ring {
    slots: Box<[AtomicU64]>,
    /// How many values were ever taken, and put: the values are the
    /// slots from `head` up to `tail`, each at its number modulo the
    /// capacity.
    head: AtomicUsize,
    tail: AtomicUsize,
    /// The task that put first, plus one; 0 before any put.
    sender: AtomicUsize,
    closed: AtomicBool,
    /// How many tasks the channel's `takers` and `putters` hold, written
    /// under its lock.
    takers: AtomicUsize,
    putters: AtomicUsize,
}

impl Ring {
    pub(super) fn new(capacity: usize) -> Self {
        Ring {
            slots: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            sender: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
            takers: AtomicUsize::new(0),
            putters: AtomicUsize::new(0),
        }
    }

    /// The values still in the ring, as the channel is freed.
    pub(super) fn drain(&self) -> Vec<u64> {
        let (head, tail) = (self.head.load(Acquire), self.tail.load(Acquire));
        (head..tail).map(|i| self.slot(i).load(Relaxed)).collect()
    }

    fn slot(&self, i: usize) -> &AtomicU64 {
        &self.slots[i % self.slots.len()]
    }

    /// Whether the sender may put now: there is room.
    fn room(&self) -> bool {
        self.tail.load(Relaxed) - self.head.load(SeqCst) < self.slots.len()
    }
}

/// Op `op` on `chan` when it was made with `one_sender: true`; `None`
/// for any other channel.
pub(super) fn op(op: RtOp, chan: i64, b: i64, c: i64, code: i64, line: i32) -> Option<i64> {
    let data = crate::heap::data(chan).borrow();
    let obj: &ChanObj = match &*data {
        Data::Channel(c) => c,
        Data::Receiver(r) => r.chan(),
        _ => return None,
    };
    let ring = obj.ring.as_ref()?;
    let ch = Chan {
        obj,
        ring,
        many: many_workers(),
    };
    Some(match op {
        RtOp::ChanPut => {
            ch.put(b, item_type(chan), None, line);
            0
        }
        RtOp::ChanPutFor => {
            ch.put(b, item_type(chan), crate::rt_tasks::limit(c, line), line);
            0
        }
        RtOp::ChanTryPut => i64::from(ch.try_put(b, item_type(chan), line)),
        RtOp::ChanTryTake => super::try_take::optional(chan, ch.pop(), code),
        RtOp::ChanTakeFor => taken(ch.next(crate::rt_tasks::limit(b, line), line), code),
        RtOp::ChanTakeValue => {
            let v = ch.next(None, line);
            super::ENDED.set(v.is_none());
            v.unwrap_or(0) as i64
        }
        RtOp::ChanClose => {
            ch.close();
            0
        }
        _ => taken(ch.next(None, line), code),
    })
}

/// A one-sender channel, for one op.
struct Chan<'a> {
    obj: &'a ChanObj,
    ring: &'a Ring,
    /// Whether several workers run tasks (`many_workers`).
    many: bool,
}

impl Chan<'_> {
    /// The first task to put becomes the sender; any other panics.
    fn check_sender(&self, line: i32) {
        let me = crate::rt_tasks::me() + 1;
        match self.ring.sender.compare_exchange(0, me, AcqRel, Acquire) {
            Ok(_) => {}
            Err(s) if s == me => {}
            Err(_) => panic_with(
                "`put` from a second task into a channel made with `one_sender: true`",
                line,
            ),
        }
    }

    /// The value as it goes in: with several workers, a copy unless only
    /// the sender held it.
    fn sent(&self, value: i64, item: Type) -> u64 {
        if !self.many || !item.is_ref() || crate::send::sole(value as u64, item) {
            return value as u64;
        }
        let copy = crate::send::copy(value as u64, item);
        release_slot(value, item);
        copy
    }

    fn put(&self, value: i64, item: Type, limit: Limit, line: i32) {
        self.check_sender(line);
        let value = self.sent(value, item);
        loop {
            if self.ring.closed.load(SeqCst) {
                panic_with("`put` into a closed channel", line);
            }
            if self.obj.receivers.load(Acquire) == 0 {
                panic_with("`put` into a channel whose receivers are all gone", line);
            }
            if self.ring.room() {
                self.push(value);
                return;
            }
            let me = waiter(self.many);
            let ring = self.ring;
            let gone = |o: &ChanObj| o.receivers.load(SeqCst) == 0;
            if self.note(me, true, || {
                ring.room() || ring.closed.load(SeqCst) || gone(self.obj)
            }) {
                continue;
            }
            if !crate::rt_tasks::park(limit, line) {
                // Cancelled, or out of time: the value is let go of.
                self.forget(me, true);
                release_slot(value as i64, item);
                return;
            }
        }
    }

    fn try_put(&self, value: i64, item: Type, line: i32) -> bool {
        self.check_sender(line);
        let value = self.sent(value, item);
        let gone = self.obj.receivers.load(Acquire) == 0;
        if self.ring.closed.load(SeqCst) || gone || !self.ring.room() {
            release_slot(value as i64, item);
            return false;
        }
        self.push(value);
        true
    }

    /// Puts `value` in the next slot, which has room, and wakes a taker
    /// waiting, if one is.
    fn push(&self, value: u64) {
        let tail = self.ring.tail.load(Relaxed);
        self.ring.slot(tail).store(value, Relaxed);
        self.ring.tail.store(tail + 1, SeqCst);
        if self.ring.takers.load(SeqCst) > 0 {
            self.wake_one(false);
        }
    }

    /// The next value, if there is one now; a putter waiting wakes.
    fn pop(&self) -> Option<u64> {
        loop {
            let head = self.ring.head.load(SeqCst);
            if head == self.ring.tail.load(SeqCst) {
                return None;
            }
            // Read before the slot is taken: once `head` moves on, the
            // sender may fill it again. A read that loses the race is
            // dropped.
            let v = self.ring.slot(head).load(Relaxed);
            if self
                .ring
                .head
                .compare_exchange(head, head + 1, SeqCst, Relaxed)
                .is_ok()
            {
                if self.ring.putters.load(SeqCst) > 0 {
                    self.wake_one(true);
                }
                return Some(v);
            }
        }
    }

    /// The next value, waiting for one; `None` once the channel is closed
    /// and empty, or the wait was cancelled or ran out of time.
    fn next(&self, limit: Limit, line: i32) -> Option<u64> {
        loop {
            if let Some(v) = self.pop() {
                return Some(v);
            }
            if self.ring.closed.load(SeqCst) {
                // A value put just before the close is still taken.
                return self.pop();
            }
            let me = waiter(self.many);
            let ring = self.ring;
            let any = || ring.head.load(SeqCst) != ring.tail.load(SeqCst);
            if self.note(me, false, || any() || ring.closed.load(SeqCst)) {
                continue;
            }
            if !crate::rt_tasks::park(limit, line) {
                self.forget(me, false);
                return None;
            }
        }
    }

    fn close(&self) {
        self.ring.closed.store(true, SeqCst);
        let waiting: Vec<Waiter> = {
            let mut st = self.obj.lock();
            self.ring.takers.store(0, SeqCst);
            self.ring.putters.store(0, SeqCst);
            let takers = std::mem::take(&mut st.takers);
            let putters = std::mem::take(&mut st.putters);
            takers.into_iter().chain(putters).collect()
        };
        waiting.into_iter().for_each(|w| wake(self.many, w));
    }

    /// Notes `me` as waiting (a putter, or a taker), then looks again with
    /// `ready`: when it says the wait is over already, `me` is taken off
    /// the list again and this gives `true`, to try once more.
    fn note(&self, me: Waiter, putter: bool, ready: impl Fn() -> bool) -> bool {
        let mut st = self.obj.lock();
        let (list, count) = if putter {
            (&mut st.putters, &self.ring.putters)
        } else {
            (&mut st.takers, &self.ring.takers)
        };
        list.push_back(me);
        count.store(list.len(), SeqCst);
        if !ready() {
            return false;
        }
        list.retain(|w| w.0 != me.0);
        count.store(list.len(), SeqCst);
        true
    }

    /// Takes `me` off its list, after a wait that was cut short.
    fn forget(&self, me: Waiter, putter: bool) {
        let mut st = self.obj.lock();
        let (list, count) = if putter {
            (&mut st.putters, &self.ring.putters)
        } else {
            (&mut st.takers, &self.ring.takers)
        };
        list.retain(|w| w.0 != me.0);
        count.store(list.len(), SeqCst);
    }

    /// Wakes the first putter waiting, or the first taker.
    fn wake_one(&self, putter: bool) {
        let w = {
            let mut st = self.obj.lock();
            let (list, count) = if putter {
                (&mut st.putters, &self.ring.putters)
            } else {
                (&mut st.takers, &self.ring.takers)
            };
            let w = list.pop_front();
            count.store(list.len(), SeqCst);
            w
        };
        if let Some(w) = w {
            wake(self.many, w);
        }
    }
}
