// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Agents explored by `kavach test` (spec 11.6): each agent of the
//! program gets many scenarios, each a fresh agent sent 1 to 8 generated
//! events, with its capabilities faked, the clock moved between events
//! and each approval request answered by the scenario. A panic, a secret
//! that got out or a call missing from the audit log fails the run;
//! findings are only shown (`explore_report.rs`).

use super::targets::Target;
use super::values::{Pick, Rng};
use crate::agents::Running;
use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{AgentDecl, AgentMember, FnDecl, ItemKind, Span};
use kavach_runtime_core::agents::Answered;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// What the agent of the scenario running now did, as its guard saw it.
pub(crate) struct Scene {
    /// The scenario's own choices for its approval requests.
    rng: Rng,
    /// Each limit rule checked in this event: its index, and whether it
    /// held.
    rules: Vec<(usize, bool)>,
    /// Each `approve` whose condition held: its index and its label.
    pub(crate) asked: Vec<(usize, String)>,
    /// How each was answered, by its index.
    answers: Vec<(usize, Answered)>,
    /// This event's capability calls, in order, and whether each succeeded.
    calls: Vec<(String, bool)>,
    /// The prompts of its `ask`s.
    pub(crate) prompts: Vec<String>,
    /// The calls its guard checked: each needs an audit entry.
    pub(crate) checked: usize,
    /// The numbers in the agent's rules: an answer may be one of them.
    near: Vec<i128>,
}

impl Scene {
    fn new(seed: u64, near: Vec<i128>) -> Scene {
        Scene {
            rng: Rng::new(seed ^ 0xA9_9E0E),
            rules: Vec::new(),
            asked: Vec::new(),
            answers: Vec::new(),
            calls: Vec::new(),
            prompts: Vec::new(),
            checked: 0,
            near,
        }
    }

    /// How the answer of an `ask` or of a capability is chosen: one in
    /// four is a value always tried first, as an event's arguments are,
    /// with the numbers in the agent's rules among them (spec 11.6).
    pub(crate) fn pick(&self, rng: &mut Rng) -> (Pick, Vec<i128>) {
        match rng.below(4) {
            0 => (Pick::Edge(rng.below(1 << 16)), self.near.clone()),
            _ => (Pick::Random, Vec::new()),
        }
    }

    /// Limit rule `i` was checked, and held or not.
    pub(crate) fn rule_checked(&mut self, i: usize, ok: bool) {
        self.rules.push((i, ok));
    }

    /// The scenario's answer to the request of `label`.
    pub(crate) fn answer(&mut self, label: &str) -> Answered {
        let answer = match self.rng.below(3) {
            0 => Answered::Approved,
            1 => Answered::Rejected,
            _ => Answered::TimedOut,
        };
        if let Some((k, _)) = self.asked.iter().find(|(_, l)| l == label) {
            self.answers.push((*k, answer));
        }
        answer
    }
}

/// What all of an agent's scenarios came to, for its report.
#[derive(Default)]
pub(super) struct Tally {
    /// Each limit rule: calls it allowed, refused, and let through broken
    /// (`observe` mode).
    pub(super) rules: BTreeMap<usize, [usize; 3]>,
    /// Each `approve`: times asked, approved, rejected, timed out.
    pub(super) approvals: BTreeMap<usize, [usize; 4]>,
    /// "B fails after A succeeded": the scenarios each pair came up in.
    pub(super) pairs: BTreeMap<(String, String), usize>,
}

/// How one scenario ended.
enum Ended {
    Ran,
    Failed(String),
    NotExplored(String),
}

impl<'a> Interp<'a> {
    /// Explores every agent of the program's own code (spec 11.6).
    /// Returns how many failed.
    pub(crate) fn explore_agents(&mut self, opts: &crate::TestOptions) -> usize {
        let agents: Vec<&'a AgentDecl> = (self.c.own_items().iter())
            .filter(|i| self.is_of(opts.module, i.span.start))
            .filter_map(|i| match &i.kind {
                ItemKind::Agent(a) => Some(a),
                _ => None,
            })
            .collect();
        let mut failed = 0;
        for a in agents {
            failed += usize::from(self.explore(a, opts));
        }
        failed
    }

    /// Runs `a`'s scenarios and prints its report: whether it failed.
    fn explore(&mut self, a: &'a AgentDecl, opts: &crate::TestOptions) -> bool {
        let name = a.name.name.clone();
        let mut targets = Vec::new();
        for m in &a.members {
            let AgentMember::On(f) = m else { continue };
            match self.target(f, None) {
                Ok(t) => targets.push(t),
                Err(why) => {
                    let line = format!("{name}   not explored: {}: {why}\n", f.name.name);
                    self.out.push_str(&line);
                    return false;
                }
            }
        }
        if targets.is_empty() {
            return false;
        }
        // Numbers in its `limit` and `approve` conditions are tried as a
        // `require`'s are (spec 11.6, *Events*), so each rule's edge is
        // reached.
        let (rules, _, approvals) = self.guards(&a.members);
        let texts = (rules.iter().map(|r| r.text.clone()))
            .chain(self.approval_texts(&approvals))
            .collect::<Vec<_>>();
        let near = super::targets::numbers_in(texts.iter().map(String::as_str));
        for t in &mut targets {
            t.near.extend(&near);
            t.near.sort_unstable();
            t.near.dedup();
        }
        let mut tally = Tally::default();
        let (mut ran, mut failure) = (0, None);
        for n in 0..opts.cases {
            let seed = Rng::hash(opts.seed, &format!("{name}#{n}"));
            match self.scenario(a, &targets, seed, opts.step_budget, &mut tally) {
                Ended::Ran => ran += 1,
                Ended::Failed(why) => {
                    ran += 1;
                    failure.get_or_insert(format!("scenario {n}: {why}"));
                    // One crash hides no other from `audit --panics`.
                    if !self.tables.watching {
                        break;
                    }
                }
                Ended::NotExplored(why) => {
                    self.out
                        .push_str(&format!("{name}   not explored: {why}\n"));
                    return false;
                }
            }
        }
        self.report(a, ran, &tally, failure)
    }

    /// One scenario, in a world of its own, its output hidden.
    fn scenario(
        &mut self,
        a: &'a AgentDecl,
        targets: &[Target<'a>],
        seed: u64,
        budget: u64,
        tally: &mut Tally,
    ) -> Ended {
        let frames = self.frames.len();
        self.case = crate::run::running(format!("exploring `{}`", a.name.name));
        self.testing = true;
        self.step_limit = Some(budget);
        self.dry_calls = seed;
        self.random = Some(Rng::new(seed));
        let world = crate::fakes::World::new(seed);
        self.fake = Some(Rc::new(RefCell::new(world)));
        let near = targets.iter().flat_map(|t| t.near.clone()).collect();
        self.scene = Some(Rc::new(RefCell::new(Scene::new(seed, near))));
        let (ended, ..) = self.apart(|i| i.events(a, targets, seed, tally));
        self.scene = None;
        self.fake = None;
        self.random = None;
        self.step_limit = None;
        self.testing = false;
        self.running.clear();
        self.frames.truncate(frames);
        crate::run::finished(std::mem::take(&mut self.case));
        ended
    }

    /// The scenario's events, sent to a fresh agent, and its checks.
    fn events(
        &mut self,
        a: &'a AgentDecl,
        targets: &[Target<'a>],
        seed: u64,
        tally: &mut Tally,
    ) -> Ended {
        let agent = match self.start_agent(a, Vec::new(), a.name.span) {
            Ok(Value::Agent(agent)) => agent,
            Err(Flow::Panic(m, _)) => return Ended::Failed(format!("starting it panicked ({m})")),
            _ => return Ended::NotExplored("it doesn't start in a test".into()),
        };
        let mut rng = Rng::new(seed);
        let windows: Vec<i64> = (agent.guard.borrow().rules.iter())
            .filter_map(|r| r.window_ms())
            .collect();
        let (mut shown, mut secrets, mut pairs) = (Vec::new(), Vec::new(), BTreeSet::new());
        for k in 0..1 + rng.below(8) {
            if k > 0 {
                let step = clock_step(&mut rng, &windows);
                if step > 0 {
                    self.move_clock(&agent, step);
                    shown.push(format!("{} later", shown_ms(step)));
                }
            }
            let t = &targets[rng.below(targets.len())];
            // One argument in four is a value always tried first (11.3).
            let args: Option<Vec<Value<'a>>> = (t.params.iter())
                .map(|g| {
                    let pick = match rng.below(4) {
                        0 => Pick::Edge(rng.below(1 << 16)),
                        _ => Pick::Random,
                    };
                    self.generate(g, pick, &t.near, &mut rng, 0)
                })
                .collect();
            let Some(args) = args else { continue };
            args.iter().for_each(|v| secrets_in(v, &mut secrets));
            let code: Vec<String> = args.iter().map(|v| self.code_of(v)).collect();
            shown.push(format!("{}({})", t.f.name.name, code.join(", ")));
            self.steps = 0;
            self.reached_c = false;
            agent.guard.borrow_mut().next_request();
            self.running.push(Rc::clone(&agent));
            let call_args = args.into_iter().map(|v| (None, v)).collect();
            let result = self.call_fn(t.f, None, call_args, t.f.name.span);
            self.running.pop();
            if self.reached_native(&result) {
                return Ended::NotExplored(format!("{}: {}", t.f.name.name, super::NATIVE_ONLY));
            }
            match result {
                Err(Flow::Panic(m, _)) if m == crate::interp::OUT_OF_BUDGET => {
                    return Ended::NotExplored(format!("{}: {}", t.f.name.name, super::TOO_SLOW));
                }
                // Its own `require` refused the event: not a valid one.
                Err(Flow::Panic(_, at)) if super::in_require(t.f, at) => {
                    shown.pop();
                }
                Err(Flow::Panic(m, at)) => {
                    if self.tables.watching {
                        let event = shown.pop().unwrap_or_default();
                        self.tables
                            .crashed
                            .borrow_mut()
                            .push((at, m.clone(), event));
                    }
                    let (path, line) = self.c.shown_location(at.start);
                    let code = self.text(at).lines().next().unwrap_or("").trim();
                    let sent = shown.join(", ");
                    return Ended::Failed(format!(
                        "panicked ({m})\n      {path}:{line}   {code}\n    {sent}"
                    ));
                }
                _ => {}
            }
            self.take_event(&agent, tally, &mut pairs);
        }
        let kept = (agent.guard.borrow().kept.as_ref())
            .map(|k| k.lock().unwrap_or_else(|e| e.into_inner()).clone())
            .unwrap_or_default();
        let checked = self.scene.as_ref().map_or(0, |s| s.borrow().checked);
        if kept.len() < checked {
            let missing = checked - kept.len();
            let sent = shown.join(", ");
            return Ended::Failed(format!(
                "{missing} capability calls have no entry in the audit log\n    {sent}"
            ));
        }
        let prompts = self.scene.as_ref().map(|s| s.borrow().prompts.join("\n"));
        let places = [
            ("the audit log", kept.join("\n")),
            ("a prompt", prompts.unwrap_or_default()),
            ("the output", self.printed_so_far()),
        ];
        for s in &secrets {
            if let Some((place, _)) = places.iter().find(|(_, text)| text.contains(s.as_str())) {
                let sent = shown.join(", ");
                return Ended::Failed(format!("a secret reached {place}\n    {sent}"));
            }
        }
        for p in pairs {
            *tally.pairs.entry(p).or_default() += 1;
        }
        Ended::Ran
    }

    /// What one event did, added to the agent's tally; a failure right
    /// after another call's success, ending the event, is noted in
    /// `pairs` (spec 11.6, *Findings*).
    fn take_event(
        &mut self,
        agent: &Running<'a>,
        tally: &mut Tally,
        pairs: &mut BTreeSet<(String, String)>,
    ) {
        let observe =
            agent.guard.borrow().settings.mode == kavach_runtime_core::agents::Mode::Observe;
        let Some(scene) = &self.scene else { return };
        let mut scene = scene.borrow_mut();
        for (i, ok) in scene.rules.drain(..) {
            let n = if ok {
                0
            } else if observe {
                2
            } else {
                1
            };
            tally.rules.entry(i).or_default()[n] += 1;
        }
        for (k, _) in scene.asked.drain(..) {
            tally.approvals.entry(k).or_default()[0] += 1;
        }
        for (k, answer) in scene.answers.drain(..) {
            let n = match answer {
                Answered::Approved => 1,
                Answered::Rejected => 2,
                Answered::TimedOut => 3,
            };
            tally.approvals.entry(k).or_default()[n] += 1;
        }
        if let Some((failed, false)) = scene.calls.last() {
            let mut before = scene.calls.iter().rev().skip(1);
            if let Some((ok, _)) = before.find(|(n, ok)| *ok && n != failed) {
                pairs.insert((ok.clone(), failed.clone()));
            }
        }
        scene.calls.clear();
    }

    /// `ms` passes for the explored agent: its limit windows and the
    /// scenario's `Clock` fake both move on (spec 11.6).
    pub(crate) fn move_clock(&mut self, agent: &Running<'a>, ms: i64) {
        if ms > 0 {
            agent.guard.borrow().move_clock(ms);
            let _ = self.fake_clock(i128::from(ms));
        }
    }

    /// A capability call of an explored agent (spec 11.6): through its
    /// guard, then the fake of 11.5 instead of an implementation.
    pub(crate) fn explored_call(
        &mut self,
        decl: &'a FnDecl,
        call: &str,
        args: crate::calls::Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let Some(agent) = self.running.last().cloned() else {
            return self.fake(decl);
        };
        let named = crate::agents::named_args(decl, &args);
        let shown = self.shown_call(call, &named, decl);
        let check = self.check_call(&agent, (call, &shown, 0), None, &named, true, span)?;
        if let Some(why) = check.refused.clone() {
            agent
                .guard
                .borrow()
                .audit(&check, &format!("denied: {why}"));
            self.called(call, false);
            return Err(self.denied(decl, &why));
        }
        let result = self.fake(decl);
        {
            let shown = match &result {
                Ok(v) => format!("ok {}", self.shown_value(decl, v)),
                Err(Flow::Fail(e)) => format!("error {}", self.shown_in_line(e, true)),
                Err(_) => String::new(),
            };
            let mut guard = agent.guard.borrow_mut();
            match &result {
                Ok(_) => {
                    guard.record(&check);
                    guard.audit(&check, &shown);
                }
                Err(Flow::Fail(_)) => {
                    guard.unrecord(&check);
                    guard.audit(&check, &shown);
                }
                Err(_) => guard.let_go(&check),
            }
        }
        self.called(call, result.is_ok());
        result
    }

    fn called(&mut self, call: &str, ok: bool) {
        if let Some(scene) = &self.scene {
            scene.borrow_mut().calls.push((call.to_string(), ok));
        }
    }
}

/// How far the clock moves before an event: not at all, a second, or a
/// second less or more than one of the agent's limit windows.
fn clock_step(rng: &mut Rng, windows: &[i64]) -> i64 {
    let mut steps = vec![0, 1_000];
    for w in windows {
        steps.extend([w - 1_000, w + 1_000]);
    }
    steps[rng.below(steps.len())]
}

/// `90061000` as `1d 1h 1m 1s`, from its largest unit.
pub(super) fn shown_ms(ms: i64) -> String {
    let s = ms / 1000;
    let parts = [
        (s / 86_400, "d"),
        (s / 3_600 % 24, "h"),
        (s / 60 % 60, "m"),
        (s % 60, "s"),
    ];
    let first = parts.iter().position(|(n, _)| *n > 0).unwrap_or(3);
    let shown: Vec<String> = parts[first..]
        .iter()
        .map(|(n, u)| format!("{n}{u}"))
        .collect();
    shown.join(" ")
}

/// How many letters a secret's text has at least, so that no other text
/// of a scenario holds it by chance.
const SECRET_LETTERS: usize = 8;

impl<'a> Interp<'a> {
    /// The value of a `secret` field in a scenario: a text long enough to
    /// be looked for becomes one of capital letters, which no generated
    /// text has, so a plain field is never taken for the secret.
    pub(super) fn own_secret(&self, v: Value<'a>, rng: &mut Rng) -> Value<'a> {
        let letters = match &v {
            Value::Str(s) => s.chars().count(),
            _ => 0,
        };
        if letters < 4 {
            return v;
        }
        let text: String = (0..letters.max(SECRET_LETTERS))
            .map(|_| (b'A' + rng.below(26) as u8) as char)
            .collect();
        self.str_value(&text)
    }
}

/// The text of each `secret` field in `v`, 4 characters or longer.
fn secrets_in(v: &Value<'_>, out: &mut Vec<String>) {
    match v {
        Value::Record { fields, .. } | Value::Variant { fields, .. } => {
            for f in fields.iter() {
                match &f.value {
                    Value::Str(s) if f.secret && s.chars().count() >= 4 => out.push(s.to_string()),
                    other => secrets_in(other, out),
                }
            }
        }
        Value::List(items) => items.iter().for_each(|x| secrets_in(x, out)),
        _ => {}
    }
}
