// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `Tasks` (spec 9.2, decision 0320): an owner of tasks, which its
//! copies share. `tasks.spawn(x)` moves the task `spawn x` has just
//! started from the spawning frame's `spawned` list to the owner. When the
//! last copy goes, the owner waits in the queue of values let go of
//! (`drops.rs`), and at the next statement boundary its tasks are
//! cancelled and waited for, in the order they were spawned, as native
//! code does when it frees the object (`runtime/native/src/rt_task_owners.rs`).

use crate::interp::Interp;
use crate::tasks::TaskHandle;
use crate::value::{Flow, Value};
use kavach_ast::Span;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// The tasks of one `Tasks`.
pub struct Owner<'a> {
    tasks: RefCell<Vec<Arc<TaskHandle<'a>>>>,
    /// Where an owner let go of waits for its tasks to end.
    queue: Rc<crate::drops::Waiting<'a>>,
}

impl std::fmt::Debug for Owner<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tasks({})", self.tasks.borrow().len())
    }
}

/// The last copy went: its tasks wait to end, in an owner of their own.
impl Drop for Owner<'_> {
    fn drop(&mut self) {
        let tasks = std::mem::take(self.tasks.get_mut());
        if tasks.is_empty() {
            return;
        }
        let ending = Owner {
            tasks: RefCell::new(tasks),
            queue: Rc::clone(&self.queue),
        };
        self.queue.push(Value::Tasks(Rc::new(ending)));
    }
}

impl<'a> Interp<'a> {
    /// `Tasks()`: an owner with no tasks.
    pub(crate) fn new_owner(&self) -> Value<'a> {
        Value::Tasks(Rc::new(Owner {
            tasks: RefCell::default(),
            queue: Rc::clone(&self.drops),
        }))
    }

    /// `owner.spawn(x)`: `task`, which `spawn x` has just started, is the
    /// owner's from now on. Given back.
    pub(crate) fn adopt(&mut self, owner: &Owner<'a>, task: Value<'a>) -> Value<'a> {
        let Value::Task(t) = &task else {
            return task;
        };
        let frame = self.frames.last_mut().expect("a frame");
        // Not there when it ran at once, with no scheduler.
        let Some(at) = frame.spawned.iter().rposition(|h| Arc::ptr_eq(h, &t.0)) else {
            return task;
        };
        let handle = frame.spawned.remove(at);
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        handle.unread.adopted.store(true, relaxed);
        let mut held = owner.tasks.borrow_mut();
        held.push(handle);
        // A long-lived owner, as a server's, lets go of the tasks that
        // ended as its list doubles; a handle the program kept still has
        // the result.
        if let Some(tasks) = &self.tasks
            && held.len() >= 64
            && held.len().is_power_of_two()
        {
            held.retain(|h| !tasks.sched.is_done(h.id));
        }
        drop(held);
        task
    }

    /// An owner let go of: its tasks still running are cancelled, then
    /// each is waited for (spec 9.2).
    pub(crate) fn end_owned(&mut self, owner: &Owner<'a>, span: Span) -> Result<(), Flow<'a>> {
        let tasks = std::mem::take(&mut *owner.tasks.borrow_mut());
        let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
            return Ok(());
        };
        for t in &tasks {
            sched.cancel_with(self.task, t.id);
        }
        for t in &tasks {
            if sched.is_done(t.id) {
                continue;
            }
            self.flush();
            if let Err(stop) = sched.join(self.task, t.id) {
                return Err(self.stopped(stop, span));
            }
        }
        Ok(())
    }
}
