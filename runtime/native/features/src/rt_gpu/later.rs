// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reductions a loop doesn't wait for (spec 15.2, decision 0067): the
//! runtime side of the code `compiler/passes/src/gpu_later.rs` makes. Each
//! round's reduction goes into the GPU's queue, and into a queue here. The
//! program takes the oldest out, with `GpuLaterNext`, only when too much is
//! under way, or the newest must run on the CPU, or the loop has ended; so
//! the next chunk is read and copied over while the GPU works.

use super::reduce::{combine, gave_value, plan};
use super::{bring_back, fetch, message, slot, take_alone, with_kernel_bytes};
use crate::heap::release;
use crate::rt::{panic_with, type_of};
use crate::rt_tasks::ME;
use kavach_kir::{RtOp, Type};
use kavach_runtime_core::tasks::TaskId;
use kavach_runtime_gpu::{GpuError, Items, Later};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

/// The most rounds under way, and the most bytes of GPU memory they may
/// take: a round's items and its results. Measured on 2 GB in chunks of
/// 64 MB (benchmarks/gpu), 3 and 4 rounds were no faster than 2.
const ROUNDS: usize = 2;
const BYTES: usize = 1 << 30;

/// A round's reduction.
struct Round {
    list: i64,
    op: RtOp,
    ty: Type,
    line: i32,
    /// The work under way; none when the CPU must do it.
    work: Option<Work>,
}

struct Work {
    later: Later,
    kernel: String,
    /// The list's items in GPU memory, when they left the table (`kept.rs`)
    /// for this round, and whether they are only there.
    items: Option<(kavach_runtime_gpu::Resident, bool)>,
    /// How many `map`s' stop flags came before it.
    flags: u64,
    bytes: usize,
}

thread_local! {
    /// The queues by number, with the task that made each, each with
    /// something in it.
    static QUEUES: RefCell<Vec<(i64, TaskId, VecDeque<Round>)>> = const { RefCell::new(Vec::new()) };
    static NEXT: Cell<i64> = const { Cell::new(0) };
    /// The round just made, for its queue.
    static MADE: RefCell<Option<Round>> = const { RefCell::new(None) };
    /// The value and list of the round `GpuLaterNext` gave.
    static GIVEN: Cell<(i64, i64)> = const { Cell::new((0, 0)) };
}

/// `GpuLaterNew`.
pub(super) fn new_queue() -> i64 {
    let _ = crate::rt_task_errors::GPU_SUMS.set((made_so_far, let_go_after_panic));
    NEXT.with(|n| n.replace(n.get() + 1))
}

/// `GpuSumLater`, `GpuMinLater` or `GpuMaxLater`.
pub(super) fn add(op: RtOp, list: i64, closure: i64, text: i64, code: i64, line: i32) -> i64 {
    let op = match op {
        RtOp::GpuSumLater => RtOp::GpuSum,
        RtOp::GpuMinLater => RtOp::GpuMin,
        _ => RtOp::GpuMax,
    };
    let p = plan(op, list, closure, text);
    let later = p.wanted.then(|| match &p.on_gpu {
        Some(r) => {
            kavach_runtime_gpu::reduce_later(&p.kernel, Items::Resident(r), p.n, &p.captures)
        }
        None => with_kernel_bytes(list, p.item, p.n, |b| {
            kavach_runtime_gpu::reduce_later(&p.kernel, Items::Bytes(b), p.n, &p.captures)
        }),
    });
    let work = match later {
        Some(Ok(later)) => Some(Work {
            later,
            bytes: 2 * p
                .on_gpu
                .as_ref()
                .map_or(0, kavach_runtime_gpu::Resident::bytes),
            // A slice read in place stays a slice not made yet.
            items: (!p.in_place).then(|| take_alone(list)).flatten(),
            flags: kavach_runtime_gpu::flags_so_far(),
            kernel: p.kernel,
        }),
        _ => {
            // The CPU reads the list.
            fetch(list, line);
            None
        }
    };
    let round = Round {
        list,
        op,
        ty: type_of(code),
        line,
        work,
    };
    MADE.with(|m| *m.borrow_mut() = Some(round));
    0
}

/// `GpuLaterNext`: adds the round just made to queue `q`, and whether one
/// is due: its statement runs now, with what `GpuLaterValue` and
/// `GpuLaterList` give.
pub(super) fn next(q: i64, all: i64) -> i64 {
    let made = MADE.with(|m| m.borrow_mut().take());
    let due = QUEUES.with(|queues| {
        let mut queues = queues.borrow_mut();
        let at = match queues.iter().position(|(id, ..)| *id == q) {
            Some(at) => at,
            None if made.is_some() => {
                queues.push((q, ME.get(), VecDeque::new()));
                queues.len() - 1
            }
            None => return None,
        };
        let rounds = &mut queues[at].2;
        rounds.extend(made);
        let bytes: usize = rounds
            .iter()
            .filter_map(|r| r.work.as_ref())
            .map(|w| w.bytes)
            .sum();
        let waits = all != 0
            || rounds.len() > ROUNDS
            || bytes > BYTES
            || rounds.iter().any(|r| r.work.is_none());
        let round = if waits { rounds.pop_front() } else { None };
        if rounds.is_empty() {
            queues.swap_remove(at);
        }
        round
    });
    match due {
        Some(round) => {
            finish(round);
            1
        }
        None => 0,
    }
}

/// The number the next queue gets.
fn made_so_far() -> i64 {
    NEXT.get()
}

/// After a panic stopped the running task, or a handler it ran: lets go
/// of the rounds that the loops it left still had under way, in the
/// task's queues numbered `from` on (spec 15.2). Their statements never
/// run, and the GPU's work is dropped unread.
fn let_go_after_panic(from: i64) {
    let me = ME.get();
    let mut left = Vec::new();
    QUEUES.with(|queues| {
        queues.borrow_mut().retain_mut(|(id, task, rounds)| {
            let theirs = *task == me && *id >= from;
            if theirs {
                left.extend(rounds.drain(..));
            }
            !theirs
        });
    });
    for round in left {
        release(round.list);
    }
}

/// Waits for `round`, and leaves its value, or its list on the CPU for the
/// statement to work it out from. A `gpu fn`'s panic comes here.
fn finish(round: Round) {
    let list = round.list;
    let Some(work) = round.work else {
        GIVEN.set((0, list));
        return;
    };
    let res = work.later.wait();
    if let Some((code, a, b, line, kernel)) = kavach_runtime_gpu::finish_before(work.flags) {
        panic_with(&message(code, a, b, &kernel), line as i32)
    }
    let signed = round.ty == Type::I32;
    let value = match res {
        Ok(partials) => combine(round.op, &partials, signed),
        // Code 1: a partial sum overflowed; the CPU adds it in order.
        Err(GpuError::Unavailable | GpuError::Stopped { code: 1, .. }) => None,
        Err(GpuError::Stopped {
            code,
            a,
            b,
            line: at,
        }) => {
            let at = i32::try_from(at)
                .ok()
                .filter(|l| *l > 0)
                .unwrap_or(round.line);
            panic_with(&message(code, a, b, &work.kernel), at)
        }
    };
    match value {
        Some(v) => {
            gave_value();
            GIVEN.set((slot(v, round.ty) as i64, list));
        }
        None => {
            match &work.items {
                Some((items, true)) => bring_back(list, items),
                Some(_) => {}
                None => {
                    fetch(list, round.line);
                }
            }
            GIVEN.set((0, list));
        }
    }
}

/// `GpuLaterValue`.
pub(super) fn value() -> i64 {
    GIVEN.get().0
}

/// `GpuLaterList`: the list, handed over.
pub(super) fn list() -> i64 {
    GIVEN.get().1
}

#[cfg(test)]
mod tests {
    use super::*;
    use kavach_kir::{FieldShape, Shape};

    /// Puts a round that holds `list` into queue `id` of task `task`.
    fn queue(id: i64, task: TaskId, list: i64) {
        let round = Round {
            list,
            op: RtOp::GpuSum,
            ty: Type::I32,
            line: 0,
            work: None,
        };
        QUEUES.with(|q| q.borrow_mut().push((id, task, VecDeque::from([round]))));
    }

    /// A panic lets go of the rounds its task's loops had under way, in the
    /// queues from the one it names on, and of no other task's (spec
    /// 15.2). They used to stay, with their lists, until the program ended.
    #[test]
    fn a_panic_lets_go_of_its_tasks_rounds() {
        let field = |name: &str| FieldShape {
            name: name.into(),
            ty: Type::I64,
            secret: false,
            json: Vec::new(),
        };
        crate::shapes::set_shapes(&[Shape::Record {
            name: "Pair".into(),
            fields: vec![field("a"), field("b")],
            drop: false,
            columns: false,
        }]);
        // A record, standing for each round's list; the test keeps a
        // reference of its own to see the round's go.
        let lists: Vec<i64> = (0..3)
            .map(|_| crate::heap::alloc_fixed(Type::Ref(0), 0, 2))
            .collect();
        lists.iter().for_each(|l| crate::heap::retain(*l));
        let held = || {
            lists
                .iter()
                .map(|l| crate::heap::obj(*l).rc)
                .collect::<Vec<_>>()
        };
        ME.set(7);
        queue(0, 7, lists[0]);
        queue(1, 8, lists[1]);
        queue(2, 7, lists[2]);
        // A handler's panic, the handler having made queue 2 on.
        let_go_after_panic(2);
        assert_eq!(held(), [2, 2, 1]);
        // A task's panic: all its queues.
        let_go_after_panic(0);
        assert_eq!(held(), [1, 2, 1]);
        ME.set(8);
        let_go_after_panic(0);
        assert_eq!(held(), [1, 1, 1]);
        QUEUES.with(|q| assert!(q.borrow().is_empty()));
        lists.iter().for_each(|l| release(*l));
    }
}
