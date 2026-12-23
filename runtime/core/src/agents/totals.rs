// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What an agent's limits counted so far (spec 8.3). A program has it once
//! for each agent, however often it starts the agent (decision 0313), and
//! a call is checked and counted as one step: one that started while
//! another was checked makes that one's limits be checked again.

use super::{Check, Guard, Num, Rule, Settings, steady_ms};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// What one rule counted.
#[derive(Debug, Default)]
pub(super) struct Counted {
    /// Each call's time on the steady clock (`steady_ms`), which is
    /// negative for a call from before the program started; what it
    /// added; and the id of a call still running (0 for one that ended).
    pub(super) history: Vec<(i64, Option<Num>, u64)>,
    /// The ids of the calls under way that hold a place, for `held`.
    pub(super) under_way: Vec<u64>,
}

/// What an agent's rules counted, in the rules' order.
#[derive(Debug, Default)]
pub(super) struct Totals {
    pub(super) rules: Vec<Counted>,
    /// Goes up when a call starts, or takes more than it was counted as.
    version: u64,
    /// The last event's number in the audit log.
    request: u64,
    /// How far `kavach test` moved the clock (spec 11.6): windows see it.
    shift_ms: i64,
}

impl Totals {
    pub(super) fn version(&self) -> u64 {
        self.version
    }

    pub(super) fn now(&self) -> i64 {
        steady_ms() + self.shift_ms
    }
}

/// What the handles of each agent of a program share: its totals, by the
/// agent's name, its state file and its rules; and its journal, by file.
#[derive(Clone, Debug, Default)]
pub struct Program {
    totals: Arc<Mutex<HashMap<Agent, Shared>>>,
    journals: Arc<Mutex<HashMap<PathBuf, crate::journal::Shared>>>,
}

type Agent = (String, Option<PathBuf>, Vec<String>);
type Shared = Arc<Mutex<Totals>>;

impl Program {
    /// The totals of the agent with these settings: what its other
    /// handles count, else what its state file has.
    pub(super) fn totals(&self, settings: &Settings, rules: &[Rule]) -> Shared {
        let mut all = self.totals.lock().unwrap_or_else(|e| e.into_inner());
        let keys = rules.iter().map(Rule::key).collect();
        let agent = (settings.name.clone(), settings.state.clone(), keys);
        let started = all.entry(agent).or_insert_with(|| {
            let mut totals = Totals::default();
            totals.rules.resize_with(rules.len(), Counted::default);
            if let Some(path) = &settings.state {
                super::state::load(path, rules, &mut totals);
            }
            Arc::new(Mutex::new(totals))
        });
        Arc::clone(started)
    }

    /// What the handles of the journal at `path` share.
    pub(crate) fn journal(&self, path: &Path) -> crate::journal::Shared {
        let mut all = self.journals.lock().unwrap_or_else(|e| e.into_inner());
        all.entry(path.to_path_buf()).or_default().clone()
    }
}

impl Guard {
    pub(super) fn counted(&self) -> MutexGuard<'_, Totals> {
        self.totals.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A handler starts: its calls belong to the next request.
    pub fn next_request(&mut self) {
        let mut all = self.counted();
        all.request += 1;
        let request = all.request;
        drop(all);
        self.request = request;
    }

    /// The handler's event has number `event` in the agent's journal: its
    /// calls belong to that request, the number a person sees in
    /// `RefundBot-17-2`, which a restart keeps (spec 8.6).
    pub fn event_request(&mut self, event: i64) {
        self.request = event.max(0) as u64;
    }

    /// `kavach test` moves the clock by `ms` (spec 11.6).
    pub fn move_clock(&self, ms: i64) {
        self.counted().shift_ms += ms;
    }

    /// Rule `i`'s calls inside its window: their `sum(…)` total (`None`
    /// when nothing was added) and their count. Older calls are dropped.
    pub fn totals(&mut self, i: usize) -> (Option<Num>, i64) {
        let window = self.rules[i].window;
        let mut all = self.counted();
        let now = all.now();
        let history = &mut all.rules[i].history;
        if let Some(w) = window {
            history.retain(|(t, _, _)| now - t < w.as_millis() as i64);
        }
        let mut sum: Option<Num> = None;
        for x in history.iter().filter_map(|(_, x, _)| x.as_ref()) {
            sum = Some(match sum {
                None => x.clone(),
                Some(s) => s.add(x).unwrap_or(s),
            });
        }
        (sum, history.len() as i64)
    }

    /// The calls under way that hold a place in rule `i` (`held`, spec
    /// 8.3), not counting the one being checked.
    pub fn held(&self, i: usize) -> i64 {
        self.counted().rules[i].under_way.len() as i64
    }

    /// The call passed its checks and starts: it counts from now, and the
    /// state file is written, so a crash while it runs can't leave it
    /// uncounted (spec 8.5, decision 0062). `false`, and nothing counts,
    /// when another call started since its limits were checked, or a
    /// person was asked meanwhile: they must be checked again.
    #[must_use]
    pub fn start(&mut self, c: &mut Check) -> bool {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let mut all = self.counted();
        let reads = !c.record.is_empty() || !c.holds.is_empty();
        if reads && c.seen != all.version {
            c.seen = all.version;
            c.limits.clear();
            c.record.clear();
            c.holds.clear();
            c.tokens.clear();
            c.costs.clear();
            return false;
        }
        let now = all.now();
        for (i, x) in &c.record {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            all.rules[*i].history.push((now, x.clone(), id));
            c.started.push((*i, id));
        }
        for &i in &c.holds {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            all.rules[i].under_way.push(id);
            c.holding.push((i, id));
        }
        all.version += 1;
        self.save_state(&all);
        true
    }

    /// The call ran: it counts, with what it added (an `ask`'s tokens are
    /// known only now), and the state file is written.
    pub fn record(&mut self, c: &Check) {
        let mut all = self.counted();
        let now = all.now();
        free(&mut all, c);
        if c.started.is_empty() {
            for (i, x) in &c.record {
                all.rules[*i].history.push((now, x.clone(), 0));
            }
        }
        for ((i, id), (_, x)) in c.started.iter().zip(&c.record) {
            let history = &mut all.rules[*i].history;
            if let Some(entry) = history.iter_mut().find(|e| e.2 == *id) {
                *entry = (entry.0, x.clone(), 0);
            }
        }
        all.version += 1;
        self.save_state(&all);
    }

    /// The call failed: it no longer counts.
    pub fn unrecord(&mut self, c: &Check) {
        let mut all = self.counted();
        free(&mut all, c);
        for (i, id) in &c.started {
            all.rules[*i].history.retain(|e| e.2 != *id);
        }
        if !c.started.is_empty() {
            self.save_state(&all);
        }
    }

    /// The call stopped without an end of its own, by a panic or a cancel:
    /// it still counts, but it is no longer under way. The places it held
    /// are free again, and no `ask` waits for its answer.
    pub fn let_go(&mut self, c: &Check) {
        let mut all = self.counted();
        free(&mut all, c);
        for (i, id) in &c.started {
            for e in all.rules[*i].history.iter_mut().filter(|e| e.2 == *id) {
                e.2 = 0;
            }
        }
    }
}

fn free(all: &mut Totals, c: &Check) {
    for (i, id) in &c.holding {
        all.rules[*i].under_way.retain(|x| x != id);
    }
}
