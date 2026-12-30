// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Shared`'s lock (decision 0052): `update` takes it and lets go of it
//! with no cell left on a thread's list, and a panic lets go only of the
//! locks its own task still holds, whatever other cores do meanwhile.

use super::SharedCell;
use super::update::{UPDATING, let_go_after_panic, let_go_for_update, take_for_update};
use crate::rt_tasks::{ME, TASK};
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

fn cell() -> Arc<SharedCell> {
    Arc::new(SharedCell {
        value: Cell::new(0),
        item: kavach_kir::Type::I64,
        lent: Default::default(),
        owner: AtomicUsize::new(0),
        depth: Cell::new(0),
    })
}

/// How many cells this thread's list holds.
fn listed() -> usize {
    UPDATING.with(|u| u.borrow().len())
}

/// A cell left on this thread's list whose lock another task holds now:
/// a panic here leaves it locked for that task.
#[test]
fn a_panic_lets_go_only_of_the_locks_its_task_holds() {
    ME.set(7);
    let theirs = cell();
    theirs.owner.store(9 + 1, Ordering::Release);
    theirs.depth.set(1);
    UPDATING.with(|u| u.borrow_mut().push(Arc::clone(&theirs)));
    let mine = cell();
    take_for_update(&mine, 1);
    let_go_after_panic();
    assert_eq!(theirs.owner.load(Ordering::Acquire), 10, "theirs let go");
    assert_eq!(theirs.depth.get(), 1);
    assert_eq!(mine.owner.load(Ordering::Acquire), 0, "mine kept");
    assert_eq!(mine.depth.get(), 0);
    assert_eq!(listed(), 0);
}

/// Many cores updating one value: each takes the cell off its list when
/// it lets go of the lock, so no list keeps it.
#[test]
fn updates_on_many_cores_leave_no_cell_on_a_list() {
    let c = cell();
    // Fewer under Miri (`scripts/memcheck.sh`), which is far slower.
    let rounds = if cfg!(miri) { 500 } else { 50_000 };
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let c = Arc::clone(&c);
            std::thread::spawn(move || {
                ME.set(100 + i);
                for _ in 0..rounds {
                    take_for_update(&c, 1);
                    c.value.set(c.value.get() + 1);
                    let_go_for_update(&c);
                }
                listed()
            })
        })
        .collect();
    let left: Vec<usize> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(left, vec![0; 8]);
    assert_eq!(c.value.get(), 8 * rounds);
}

/// Two tasks, each in an `update` of one value, each updating the
/// other's value inside (spec 6.2): each thread takes its first lock,
/// waits until the other has taken its own, then reaches for the
/// other's, the order that used to wait forever. The task whose wait
/// closes the circle panics and lets go of its lock; the other ends its
/// two updates.
#[test]
fn crossed_updates_on_two_cores_end_with_one_panic() {
    let (a, b) = (cell(), cell());
    let both = Arc::new(std::sync::Barrier::new(2));
    let (done, ended) = std::sync::mpsc::channel();
    for (i, (first, second)) in [(a.clone(), b.clone()), (b.clone(), a.clone())]
        .into_iter()
        .enumerate()
    {
        let (both, done) = (Arc::clone(&both), done.clone());
        std::thread::spawn(move || {
            ME.set(200 + i);
            TASK.set(1 + i as i64);
            take_for_update(&first, 1);
            both.wait();
            let inner = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                take_for_update(&second, 1);
                second.value.set(second.value.get() + 1);
                let_go_for_update(&second);
                first.value.set(first.value.get() + 10);
                let_go_for_update(&first);
            }));
            if inner.is_err() {
                let_go_after_panic();
            }
            let _ = done.send(inner.is_ok());
        });
    }
    let limit = std::time::Duration::from_secs(10);
    let mut finished = Vec::new();
    for _ in 0..2 {
        let one = ended.recv_timeout(limit);
        assert!(one.is_ok(), "the two updates wait for each other");
        finished.extend(one);
    }
    finished.sort();
    assert_eq!(finished, vec![false, true], "one panics, one finishes");
    let mut values = [a.value.get(), b.value.get()];
    values.sort();
    assert_eq!(values, [1, 10], "the finished task's two updates, no other");
    assert_eq!(
        (
            a.owner.load(Ordering::Acquire),
            b.owner.load(Ordering::Acquire)
        ),
        (0, 0)
    );
}

/// A task holding a lock waits for one whose holder waits for nothing:
/// no circle, so no panic, only a wait.
#[test]
fn a_wait_with_no_circle_only_waits() {
    let (a, b) = (cell(), cell());
    let taken = Arc::new(std::sync::Barrier::new(2));
    let holder = {
        let (b, taken) = (Arc::clone(&b), Arc::clone(&taken));
        std::thread::spawn(move || {
            ME.set(300);
            take_for_update(&b, 1);
            taken.wait();
            std::thread::sleep(std::time::Duration::from_millis(50));
            b.value.set(5);
            let_go_for_update(&b);
        })
    };
    ME.set(301);
    take_for_update(&a, 1);
    taken.wait();
    take_for_update(&b, 1);
    assert_eq!(b.value.get(), 5);
    let_go_for_update(&b);
    let_go_for_update(&a);
    holder.join().unwrap();
    assert_eq!(listed(), 0);
}

/// `json.of` on a `Shared` whose holder waits for a lock this task holds
/// (spec 6.2): the wait would close a circle, so the task panics at the
/// `json.of` call's line, which the JSON writer is given. The other task
/// is faked, its wait noted by hand, so the circle never depends on
/// timing.
#[test]
fn a_crossed_wait_in_json_of_panics_at_its_line() {
    use super::tests::{SHARED_CMD, SHARED_IN_TUPLE, set_shapes};
    use crate::heap::{Data, alloc_fixed, data, slots_mut};
    set_shapes();
    let why = std::thread::spawn(|| {
        ME.set(400);
        TASK.set(1);
        let mine = cell();
        take_for_update(&mine, 1);
        let shared = super::shared::new_shared_on(false, 0, SHARED_CMD, 0);
        let theirs = match &*data(shared).borrow() {
            Data::Shared(c) => Arc::clone(c),
            _ => unreachable!("a Shared"),
        };
        // Task 500 holds `theirs` and waits for `mine`.
        theirs.owner.store(500 + 1, Ordering::Release);
        theirs.depth.set(1);
        let noted = || {
            super::crossed::WAITING
                .lock()
                .unwrap_or_else(|e| e.into_inner())
        };
        noted().push((500 + 1, Arc::clone(&mine)));
        let tuple = alloc_fixed(SHARED_IN_TUPLE, 0, 1);
        slots_mut(tuple)[0] = shared as u64;
        // `Json` is `Type::Ref(10)` in send's tests, so its code is 110.
        let of = kavach_kir::RtOp::JsonOf.code();
        let ended =
            std::panic::catch_unwind(|| crate::rt_json::kv_rt_json(of, tuple, 0, 0, 110, 42));
        noted().retain(|(t, _)| *t != 500 + 1);
        theirs.owner.store(0, Ordering::Release);
        let_go_after_panic();
        // The panic let go of the tuple `json.of` took, and with it the
        // `Shared` (the memory checker found it kept, 2026-12-09).
        assert_eq!(Arc::strong_count(&theirs), 1, "the Shared was freed");
        let panic = ended.expect_err("json.of panics");
        panic
            .downcast_ref::<crate::rt::TaskPanic>()
            .map(|p| p.0.clone())
    })
    .join()
    .unwrap()
    .expect("a task's panic");
    let (path, line) = crate::rt::location(42);
    assert!(why.contains("wait for each other"), "{why}");
    assert!(why.ends_with(&format!(" at {path}:{line}")), "{why}");
}

/// Cells made one after another, as for one task each on other cores,
/// share no cache line: an `update` on one core never takes another
/// core's line (false sharing).
#[test]
fn cells_made_together_share_no_cache_line() {
    let cells: Vec<Arc<SharedCell>> = (0..8).map(|_| cell()).collect();
    let lines: Vec<usize> = cells
        .iter()
        .map(|c| Arc::as_ptr(c) as usize / 128)
        .collect();
    for (i, c) in cells.iter().enumerate() {
        assert_eq!(Arc::as_ptr(c) as usize % 128, 0);
        assert!(
            !lines[i + 1..].contains(&lines[i]),
            "cell {i} shares a line"
        );
    }
}
