// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a test prints, kept apart from the report. Starting a task or
//! waiting moves what was printed so far from the interpreter into the
//! program's output (`Interp::flush`), and each task prints there itself,
//! so a place in `out` from before a test means nothing after it.

use crate::interp::Interp;
use std::sync::{Mutex, PoisonError};

/// What `text` holds, leaving it empty.
fn taken(text: &Mutex<String>) -> String {
    std::mem::take(&mut *text.lock().unwrap_or_else(PoisonError::into_inner))
}

impl<'a> Interp<'a> {
    /// Runs `body`, and gives what it and the tasks it started printed,
    /// to the output and to the errors, which stay out of the report. The
    /// agents it starts count on their own (decision 0313).
    pub(crate) fn apart<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> (T, String, String) {
        let before = (
            std::mem::take(&mut self.out),
            std::mem::take(&mut self.err),
            (self.tasks.as_mut()).map(|t| (std::mem::take(&mut t.out), std::mem::take(&mut t.err))),
        );
        let handles = std::mem::take(&mut self.handles);
        let result = body(self);
        self.handles = handles;
        self.flush();
        let (out, err) = match &self.tasks {
            Some(t) => (taken(&t.out), taken(&t.err)),
            None => (String::new(), String::new()),
        };
        // With no tasks at all, what was printed is still here.
        let out = out + &std::mem::replace(&mut self.out, before.0);
        let err = err + &std::mem::replace(&mut self.err, before.1);
        if let (Some(t), Some((out, err))) = (&mut self.tasks, before.2) {
            (t.out, t.err) = (out, err);
        }
        (result, out, err)
    }

    /// What the `body` of `apart` has printed so far.
    pub(crate) fn printed_so_far(&mut self) -> String {
        self.flush();
        match &self.tasks {
            Some(t) => (t.out.lock().unwrap_or_else(PoisonError::into_inner)).clone(),
            None => self.out.clone(),
        }
    }
}
