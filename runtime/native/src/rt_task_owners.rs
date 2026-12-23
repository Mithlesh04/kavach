// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `Tasks` in native code (spec 9.2, decision 0320): an object whose
//! data is an [`Owner`], which holds the runtime's own objects around its
//! tasks, as `SPAWNED` holds a function's (`rt_task_joins.rs`).
//! `tasks.spawn(x)` moves the task `spawn x` has just started from the
//! spawning function's share to the owner. When the object's last holder
//! lets go of it, the owner cancels its tasks and waits for them. Lowering
//! keeps the object alive to the end of its holder's block, as it does a
//! socket's (`Shape::Socket`).

use crate::heap::{Data, alloc, release};
use crate::rt_tasks::{SPAWNED, sched, task_of, with_task};
use kavach_kir::RtOp;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// The tasks of one `Tasks`, which its copies share.
pub struct Owner {
    tasks: Mutex<Vec<i64>>,
}

crate::opaque::opaque_kind!(OWNER, Owner, wrap, unwrap, |_: &Owner| "<Tasks>"
    .to_string());

/// The last holder let go: the tasks still running are cancelled, then
/// each is waited for, in the order they were spawned.
impl Drop for Owner {
    fn drop(&mut self) {
        let tasks = std::mem::take(self.tasks.get_mut().unwrap_or_else(|e| e.into_inner()));
        if tasks.is_empty() {
            return;
        }
        crate::rt_tasks::turn();
        crate::rt_task_joins::join_all(tasks, true, 0);
    }
}

/// `TasksNew` (`code` the type of a `Tasks`) and `TasksAdopt` (operands
/// owned).
pub(crate) fn owner_op(op: RtOp, a: i64, b: i64, code: i64) -> i64 {
    match op {
        RtOp::TasksNew => {
            let owner = Arc::new(Owner {
                tasks: Mutex::default(),
            });
            alloc(crate::rt::type_of(code), Data::Socket(wrap(owner)))
        }
        RtOp::TasksAdopt => adopt(a, b),
        _ => 0,
    }
}

/// `tasks.spawn(x)`: `task`, which `spawn x` has just started, is
/// `tasks`'s from now on. Given back.
fn adopt(tasks: i64, task: i64) -> i64 {
    let owner = match &*crate::heap::data(tasks).borrow() {
        Data::Socket(o) => unwrap(o),
        _ => None,
    };
    let id = task_of(task).0;
    // The last spawned, unless it has ended and was let go of already.
    let ours = SPAWNED.with(|s| {
        let mut s = s.borrow_mut();
        let at = s.iter().rposition(|&t| task_of(t).0 == id)?;
        Some(s.remove(at))
    });
    if let (Some(owner), Some(ours)) = (owner, ours) {
        with_task(task, |t| t.adopted.store(true, Ordering::Relaxed));
        let mut held = owner.tasks.lock().unwrap_or_else(|e| e.into_inner());
        held.push(ours);
        // An owner that lives long, as a server's, lets go of the tasks
        // that ended as its list doubles; a handle the program kept still
        // has the result.
        if held.len() >= 64 && held.len().is_power_of_two() {
            let s = sched();
            held.retain(|&t| {
                let done = s.is_done(task_of(t).0);
                if done {
                    release(t);
                }
                !done
            });
        }
    }
    release(tasks);
    task
}

/// Whether object `p` is a `Tasks`, which prints as `<Tasks>` (spec 1.11).
pub(crate) fn is_tasks(p: i64) -> bool {
    matches!(&*crate::heap::data(p).borrow(), Data::Socket(o) if o.get(&OWNER).is_some())
}
