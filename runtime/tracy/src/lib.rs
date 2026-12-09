// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Spans and the GPU's work shown live in the Tracy profiler (spec 14.12,
//! decision 0123), through `tracy-client`'s safe calls, and native tasks
//! that are coroutines as Tracy fibers, one row each (decision 0175, the
//! crate's only two `unsafe` calls, in `fibers.rs`). `start` turns the
//! client on and gives `kavach_runtime_core::profiler` its hooks; only
//! `kavach run --tracy` and a program built with `--tracy` call it.

mod fibers;

use kavach_runtime_core::profiler::{self, Profiler};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tracy_client::{Client, GpuContext, GpuContextType, Span};

/// A task's open zones, innermost last: each span's id, its zone, and
/// whether the span has ended. A zone ends when it is on top, as Tracy's
/// zones nest.
type Zones<Z> = Vec<(u64, Z, bool)>;

thread_local! {
    /// This thread's open zones, by the coroutine task running as a fiber
    /// (`None`: the thread's own task). A zone begun in a fiber ends in
    /// it, so zones nest only within their own task (decision 0175).
    static ZONES: RefCell<HashMap<Option<usize>, Zones<Span>>> = RefCell::new(HashMap::new());
}

/// The GPU's context, made with its clock at the first timed work.
fn gpu_context() -> &'static Mutex<Option<GpuContext>> {
    static GPU: OnceLock<Mutex<Option<GpuContext>>> = OnceLock::new();
    GPU.get_or_init(Mutex::default)
}

/// Starts Tracy's client, which Tracy's viewer on this machine connects
/// to, and sends it every span from now on.
pub fn start() {
    let _ = Client::start();
    profiler::set(Profiler {
        begin,
        end,
        gpu,
        enter: fibers::enter,
        leave: fibers::leave,
    });
}

fn begin(id: u64, name: &str) {
    let Some(client) = Client::running() else {
        return;
    };
    let zone = client.span_alloc(Some(name), name, "kavach", 0, 0);
    let task = fibers::current();
    ZONES.with(|z| {
        z.borrow_mut()
            .entry(task)
            .or_default()
            .push((id, zone, false))
    });
}

fn end(id: u64) {
    let task = fibers::current();
    ZONES.with(|z| close(&mut z.borrow_mut(), task, id));
}

/// Marks span `id` of `task` ended, then ends every ended zone on top of
/// that task's, innermost first, by letting it go. A task's last zone
/// takes its entry with it.
fn close<Z>(zones: &mut HashMap<Option<usize>, Zones<Z>>, task: Option<usize>, id: u64) {
    let Some(open) = zones.get_mut(&task) else {
        return;
    };
    if let Some(span) = open.iter_mut().rev().find(|(i, _, _)| *i == id) {
        span.2 = true;
    }
    while open.last().is_some_and(|(_, _, ended)| *ended) {
        open.pop();
    }
    if open.is_empty() {
        zones.remove(&task);
    }
}

fn gpu(name: &str, start: u64, end: u64, period: f32) {
    let Some(client) = Client::running() else {
        return;
    };
    let mut context = gpu_context().lock().unwrap_or_else(|e| e.into_inner());
    if context.is_none() {
        *context =
            (client.new_gpu_context(Some("GPU"), GpuContextType::Invalid, start as i64, period))
                .ok();
    }
    let Some(context) = context.as_ref() else {
        return;
    };
    if let Ok(mut span) = context.span_alloc(name, name, "kavach", 0) {
        span.end_zone();
        span.upload_timestamp_start(start as i64);
        span.upload_timestamp_end(end as i64);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    /// Zones end innermost first, and one that ends under another of its
    /// task waits for it: Tracy's zones nest.
    #[test]
    fn zones_end_only_from_the_top() {
        let mut zones = HashMap::from([(None, vec![(1, "outer", false), (2, "inner", false)])]);
        super::close(&mut zones, None, 1);
        assert_eq!(
            zones[&None].len(),
            2,
            "the outer zone waits for the inner one"
        );
        super::close(&mut zones, None, 2);
        assert!(zones.is_empty());
        let mut zones = HashMap::from([(None, vec![(1, "outer", false), (2, "inner", false)])]);
        super::close(&mut zones, None, 2);
        assert_eq!(zones[&None], vec![(1, "outer", false)]);
    }

    /// Two tasks taking turns on one thread: a span of one ends at once,
    /// whatever the other has open (decision 0175).
    #[test]
    fn a_tasks_zone_waits_for_nothing_of_another_task() {
        let mut zones = HashMap::from([
            (None, vec![(1, "host's", false)]),
            (Some(7), vec![(2, "task 7's", false)]),
            (Some(8), vec![(3, "task 8's", false)]),
        ]);
        super::close(&mut zones, Some(7), 2);
        assert!(!zones.contains_key(&Some(7)), "task 7's zone ended");
        super::close(&mut zones, None, 1);
        assert_eq!(zones.len(), 1);
        assert_eq!(zones[&Some(8)], vec![(3, "task 8's", false)]);
    }
}
