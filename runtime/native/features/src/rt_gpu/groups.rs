// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An unsafe kernel's groups on the CPU (spec 15.9, decision 0220): the
//! runtime side of `GpuGroups`. The groups run one after another. Each
//! number of a group is a coroutine running the member function the
//! compiler made for the run (`compiler/lower/src/lower_gpu_group.rs`),
//! and the numbers take turns in order: each runs to its next barrier,
//! where it gives way (`GpuBarrier`), and the group goes on once all have
//! reached it. The kernel's arguments are the run's slots: a number takes
//! its `inout` lists and the group's memory out of them while it runs
//! (`GpuGroupTake`) and puts them back before it gives way
//! (`GpuGroupGive`), so the numbers pass one copy of each along, which
//! each changes in place.

use crate::heap::{items_of, release, slots_mut};
use crate::rc::retain;
use crate::rt::type_of;
use corosensei::stack::DefaultStack;
use corosensei::{Coroutine, CoroutineResult, Yielder};
use kavach_kir::{RtOp, Type};
use std::cell::{Cell, RefCell};

/// Each number's stack. A kernel calls only `gpu fn`s, which never
/// recurse (spec 15.1), so it needs little.
const MEMBER_STACK: usize = 4 * 1024 * 1024;

/// Room left below a number's limit for the runtime's own calls.
const RESERVE: usize = 1024 * 1024;

type Co = Coroutine<(), (), (), DefaultStack>;

/// The run going on: the kernel's arguments, then the group's memory.
struct Run {
    args: i64,
    memory: Vec<i64>,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
    /// The running number's yielder (a `*const Yielder<(), ()>`) and
    /// stack limit; 0 outside a group run.
    static MEMBER: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

pub(super) fn is_group(op: RtOp) -> bool {
    matches!(
        op,
        RtOp::GpuGroups | RtOp::GpuGroupTake | RtOp::GpuGroupGive | RtOp::GpuBarrier
    )
}

pub(super) fn op(op: RtOp, a: i64, b: i64, c: i64, code: i64, _line: i32) -> i64 {
    match op {
        RtOp::GpuGroups => groups(a, b, c),
        RtOp::GpuGroupTake => take(a as usize, b != 0, c as usize, code),
        RtOp::GpuGroupGive => {
            give(a as usize, b);
            0
        }
        _ => {
            barrier();
            0
        }
    }
}

/// Runs `member`, `fn(i, local, size) -> 0`, for each number of `counts`
/// (`n`, then the groups' size), group by group, over the kernel's
/// arguments `args`, which it gives back as the run left them.
fn groups(member: i64, counts: i64, args: i64) -> i64 {
    let c = items_of(counts);
    let n = c.first().map_or(0, |n| *n as usize);
    let size = c.get(1).map_or(1, |s| (*s as usize).max(1));
    release(counts);
    // SAFETY: `member` is the address of the member function the compiler
    // made for this very run (`lower_gpu_group.rs`), compiled as
    // `fn(i64, i64, i64) -> i64`; its code lives as long as the program.
    #[allow(unsafe_code)]
    let f: extern "C-unwind" fn(i64, i64, i64) -> i64 =
        unsafe { std::mem::transmute(member as usize) };
    let outer = RUN.replace(Some(Run {
        args,
        memory: Vec::new(),
    }));
    let host = crate::rt_tasks::LIMIT.get();
    let mut stacks: Vec<DefaultStack> = Vec::new();
    for group in 0..n / size {
        let base = group * size;
        let mut members: Vec<Option<Co>> = Vec::with_capacity(size);
        for m in 0..size {
            let Some(stack) = stacks
                .pop()
                .or_else(|| DefaultStack::new(MEMBER_STACK).ok())
            else {
                crate::rt::panic_with("out of memory: no stack for a number of a GPU group", 0);
            };
            members.push(Some(Coroutine::with_stack(
                stack,
                move |y: &Yielder<(), ()>, ()| {
                    crate::rt::set_stack_use(MEMBER_STACK - RESERVE);
                    MEMBER.set((
                        y as *const Yielder<(), ()> as usize,
                        crate::rt_tasks::LIMIT.get(),
                    ));
                    f((base + m) as i64, m as i64, size as i64);
                },
            )));
        }
        let mut left = size;
        while left > 0 {
            for at in 0..size {
                let Some(co) = members[at].as_mut() else {
                    continue;
                };
                let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| co.resume(())));
                MEMBER.set((0, 0));
                limit(host);
                match ran {
                    Ok(CoroutineResult::Yield(())) => {}
                    Ok(CoroutineResult::Return(())) => {
                        if let Some(done) = members[at].take() {
                            stacks.push(done.into_stack());
                        }
                        left -= 1;
                    }
                    // A panic in a spawned task ends it (spec 9.1): the
                    // other numbers are left as they are, as dropping one
                    // waiting would unwind its stack through native frames.
                    Err(panic) => {
                        members.into_iter().for_each(std::mem::forget);
                        RUN.set(outer);
                        std::panic::resume_unwind(panic);
                    }
                }
            }
        }
        // A group's memory ends with it.
        let memory = RUN.with(|r| {
            r.borrow_mut()
                .as_mut()
                .map(|r| std::mem::take(&mut r.memory))
        });
        memory.into_iter().flatten().for_each(release);
    }
    RUN.replace(outer).map_or(args, |r| r.args)
}

/// Puts back stack limit `limit` on this thread, as the one its running
/// code reads.
fn limit(limit: usize) {
    crate::rt::restore_stack_limit(limit, !crate::rt::parallel());
    crate::rt_tasks::LIMIT.set(limit);
}

/// `gpu.barrier()`: the running number gives way to the next of its
/// group, and goes on when its turn comes again.
fn barrier() {
    let (y, mine) = MEMBER.get();
    if y == 0 {
        return;
    }
    // SAFETY: `MEMBER` holds the running coroutine's yielder, set when it
    // started and again each time it goes on; the yielder lives on that
    // coroutine's stack while it runs, and a coroutine suspends only
    // itself, on the thread that resumed it.
    #[allow(unsafe_code)]
    unsafe {
        (*(y as *const Yielder<(), ()>)).suspend(())
    };
    MEMBER.set((y, mine));
    limit(mine);
}

/// Slot `k` of the run: an argument, held once more when it is read only
/// (`keep`), else taken out; or group memory of `n` items of list type
/// `code`, made zero when its group has none yet.
fn take(k: usize, keep: bool, n: usize, code: i64) -> i64 {
    RUN.with(|r| {
        let mut r = r.borrow_mut();
        let Some(run) = r.as_mut() else { return 0 };
        let count = crate::shapes::len_of(run.args);
        if k < count {
            let slot = &mut slots_mut(run.args)[k];
            let v = *slot as i64;
            match keep {
                true if crate::shapes::slot_type(run.args, k).is_ref() => retain(v),
                true => {}
                false => *slot = 0,
            }
            return v;
        }
        let j = k - count;
        if run.memory.len() <= j {
            run.memory.resize(j + 1, 0);
        }
        if run.memory[j] == 0 && n > 0 {
            run.memory[j] = zeros(type_of(code), n);
        }
        std::mem::take(&mut run.memory[j])
    })
}

/// `v` back into slot `k` of the run.
fn give(k: usize, v: i64) {
    let old = RUN.with(|r| {
        let mut r = r.borrow_mut();
        let run = r.as_mut()?;
        let count = crate::shapes::len_of(run.args);
        let slot = match k < count {
            true => &mut slots_mut(run.args)[k],
            false => {
                let j = k - count;
                if run.memory.len() <= j {
                    run.memory.resize(j + 1, 0);
                }
                return Some(std::mem::replace(&mut run.memory[j], v));
            }
        };
        Some(std::mem::replace(slot, v as u64) as i64)
    });
    // Only lists are given back: a slot holds one at most once.
    if let Some(old) = old.filter(|o| *o != 0) {
        release(old);
    }
}

/// A list of `n` items of list type `ty`, all zero: numbers, `false`, or
/// records of them.
fn zeros(ty: Type, n: usize) -> i64 {
    if crate::flat::packed(ty) {
        let words = vec![0; crate::flat::words_for(n, crate::flat::item_size(ty))];
        return crate::heap::new_list_raw(ty, 0, words, n);
    }
    match crate::flat::width(ty) {
        0 => crate::heap::alloc_slots(ty, 0, vec![0; n]),
        width => crate::heap::alloc_words(ty, vec![0; n * width]),
    }
}
