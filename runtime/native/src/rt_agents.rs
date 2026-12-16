// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Agents in native code (spec 8.3): the guards of started agents, the
//! stack of running agents, and the checks of each capability call. The
//! bookkeeping is `kavach_runtime_core::agents`, the interpreter's too, so
//! both decide and log alike. The code that calls these ops is made by
//! `compiler/lower/src/lower_agents.rs` and `lower_guard.rs`.

use crate::display::display;
use crate::heap::{release, retain, slots};
use crate::rt::type_of;
use crate::rt_agent_values::{first, num_of, shown, slot_of};
use crate::shapes::{new_text, with_str};
use kavach_kir::RtOp;
use kavach_runtime_core::agents::{Check, Guard, Mode, Num, Rule, Settings, Step, UnderWay};
use kavach_runtime_core::json::{self, Tree};
use std::cell::RefCell;
use std::sync::{Mutex, OnceLock};

/// A started agent: its guard, and from its description, every capability
/// method (`Called`), and each approval's condition as written.
pub struct Started {
    pub guard: Guard,
    calls: Vec<Called>,
    approvals: Vec<String>,
}

/// A capability's method, or a handler of the agent: its name, its parameters (secret or not), and
/// whether its result is a secret (spec 8.7).
struct Called {
    name: String,
    params: Vec<(String, bool)>,
    gives_secret: bool,
}

/// A call being checked: its agent, and while a rule is checked, whether
/// the rule used `sum` or `count` and what `sum` added.
pub(crate) struct Pending {
    agent: usize,
    pub(crate) check: Check,
    pub(crate) used: bool,
    pub(crate) added: Option<Num>,
    /// The next `approve`'s `within`, in milliseconds (`AgentWithin`).
    within: Option<i64>,
    /// An `ask`'s prompt's length in bytes (`rt_under_way.rs`).
    pub(crate) prompt_bytes: usize,
}

static STARTED: Mutex<Vec<Started>> = Mutex::new(Vec::new());
/// Sends the audit entries still waiting for a collector, at the
/// program's end. `AgentStart`'s entry, in the features crate, sets it,
/// so the programs that only run tasks link no network code.
pub static AUDIT_FINISH: OnceLock<fn()> = OnceLock::new();
static PENDING: Mutex<Vec<Option<Pending>>> = Mutex::new(Vec::new());

/// A running agent: its record, its kind, and the journaled event its
/// handler is in (spec 8.5), 0 for none; then how many capability calls
/// are under way in it. What their implementations do isn't journaled,
/// clock reads, waits and calls alike: the outermost call's outcome is.
/// Last, whether this is a task that the handler spawned.
pub(crate) type Inside = (i64, i64, i64, usize, bool);

thread_local! {
    /// The running agents, innermost last.
    pub static RUNNING: RefCell<Vec<Inside>> = const { RefCell::new(Vec::new()) };
    /// The model of this thread's last `ask` and the tokens it took, for
    /// its line in the agent's audit log (spec 8.6): `rt_ai` leaves it.
    pub static LAST_ASK: RefCell<Option<(kavach_runtime_core::agents::Asked, i64)>> = const { RefCell::new(None) };
}

/// The journal handle and name of the agent whose capability call runs
/// now, while its implementation runs.
pub(crate) fn call_running() -> Option<(i64, String)> {
    let handle = RUNNING.with(|r| match r.borrow().last() {
        Some((p, _, _, 1.., _)) => Some(slots(*p)[0] as i64),
        _ => None,
    })?;
    let name = with_agent(handle as usize, |s| s.guard.settings.name.clone());
    Some((handle, name))
}

/// The journal handle of the agent whose handler runs now, when no
/// capability's implementation is running inside it.
pub(crate) fn handler_running() -> Option<i64> {
    RUNNING.with(|r| match r.borrow().last() {
        Some((p, _, _, 0, _)) => Some(slots(*p)[0] as i64),
        _ => None,
    })
}

/// A capability call of the running agent starts, or has ended.
fn in_call(change: impl FnOnce(usize) -> usize) {
    RUNNING.with(|r| {
        if let Some(top) = r.borrow_mut().last_mut() {
            top.3 = change(top.3);
        }
    });
}

/// The journaled event the running handler is in, if any: its calls go
/// to the journal under it, whichever task makes them.
pub(crate) fn event() -> Option<i64> {
    RUNNING
        .with(|r| r.borrow().last().map(|(_, _, e, ..)| *e))
        .filter(|e| *e != 0)
}

/// The running handler's event has begun: number `event`.
pub(crate) fn set_event(event: i64) {
    RUNNING.with(|r| {
        if let Some(top) = r.borrow_mut().last_mut() {
            top.2 = event;
        }
    });
}

/// The agent ops (operands owned). `code` is the result type.
pub fn agent_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    crate::rt_tasks::turn();
    match op {
        RtOp::AgentStart => {
            let description = with_str(a, |s| s.to_string());
            release(a);
            let agent = start(&description, line);
            // One program per agent (decision 0073): its folder is locked.
            if let Some(state) = &agent.guard.settings.state
                && let Err(why) = kavach_runtime_core::agents::lock_folder(state)
            {
                crate::rt::panic_with(&why, line);
            }
            let mut started = STARTED.lock().unwrap_or_else(|e| e.into_inner());
            started.push(agent);
            (started.len() - 1) as i64
        }
        RtOp::AgentPush => {
            let handle = slots(a)[0] as usize;
            with_agent(handle, |s| s.guard.next_request());
            RUNNING.with(|r| r.borrow_mut().push((a, b, 0, 0, false)));
            0
        }
        RtOp::AgentPop => {
            if let Some((p, ..)) = RUNNING.with(|r| r.borrow_mut().pop()) {
                release(p);
            }
            0
        }
        RtOp::AgentCurrent => match RUNNING.with(|r| r.borrow().last().copied()) {
            Some((p, kind, ..)) if kind == a => {
                retain(p);
                p
            }
            _ => 0,
        },
        RtOp::AgentBegin => {
            in_call(|n| n + 1);
            let handle = a as usize;
            let (call, shown) = with_agent(handle, |s| {
                let called = &s.calls[b as usize];
                let call = &called.name;
                (call.clone(), shown(call, &called.params, c))
            });
            let prompt_bytes = match call == "Ai.ask" {
                true => with_str(slots(c)[0] as i64, str::len),
                false => 0,
            };
            release(c);
            let check = with_agent(handle, |s| s.guard.begin(&call, &shown));
            let pending = Pending {
                agent: handle,
                check,
                used: false,
                added: None,
                within: None,
                prompt_bytes,
            };
            let mut all = PENDING.lock().unwrap_or_else(|e| e.into_inner());
            match all.iter().position(Option::is_none) {
                Some(i) => {
                    all[i] = Some(pending);
                    i as i64
                }
                None => {
                    all.push(Some(pending));
                    (all.len() - 1) as i64
                }
            }
        }
        RtOp::AgentCount => with_pending(a, |p, s| {
            p.used = true;
            s.guard.totals(b as usize).1 + 1
        }),
        // `held`: the calls under way, this one too (spec 8.3).
        RtOp::AgentHeld => with_pending(a, |p, s| {
            if !p.check.holds.contains(&(b as usize)) {
                p.check.holds.push(b as usize);
            }
            s.guard.held(b as usize) + 1
        }),
        RtOp::AgentTokens
        | RtOp::AgentLimit
        | RtOp::AgentBound
        | RtOp::AgentCost
        | RtOp::AgentPrices => crate::rt_under_way::run(op, a, b, c, code, line),
        RtOp::AgentSum => {
            let ty = type_of(code);
            let x = num_of(c, ty);
            let total = with_pending(a, |p, s| {
                p.used = true;
                p.added = Some(x.clone());
                let rule = &s.guard.rules[b as usize];
                let shown = format!("limit {}: {}", rule.target, rule.text);
                match s.guard.totals(b as usize).0 {
                    Some(before) => before.add(&x).ok_or(shown),
                    None => Ok(x.clone()),
                }
            });
            // A total that doesn't fit panics, naming the rule (spec 8.3).
            let total = total.unwrap_or_else(|shown| {
                let why = format!("overflow: the total of {shown} doesn't fit in its type");
                crate::rt::panic_with(&why, line)
            });
            slot_of(&total, ty)
        }
        RtOp::AgentNeed => {
            let by = with_str(c, |t| t.to_string());
            release(c);
            with_pending(a, |p, s| {
                let when = s.approvals.get(b as usize).cloned().unwrap_or_default();
                let within = p.within.take();
                s.guard.need(&mut p.check, &by, &when, within);
                0
            })
        }
        // `within d` of the `approve` whose condition holds: `b` is `d` in
        // milliseconds.
        RtOp::AgentApprovals | RtOp::AgentAnswer => crate::rt_approvals::run(op, a, b, code),
        RtOp::AgentReplay
        | RtOp::AgentReplayWait
        | RtOp::AgentReplayEnd
        | RtOp::AgentJoining
        | RtOp::AgentJoined => crate::rt_replays::run(op, a, b, c, code, line),
        RtOp::AgentWithin => with_pending(a, |p, _| {
            p.within = Some(b);
            0
        }),
        // The last check: a call that passes starts now, and counts from
        // now, so a crash while it runs can't leave it uncounted (decision
        // 0062).
        // A request a person answers later (decision 0072) is looked at
        // each second, with the locks let go meanwhile, so other tasks
        // and agents go on.
        RtOp::AgentDecide => loop {
            // A `test` block's `approvals: [yes, no]` (spec 11.8).
            if let Some(refused) = crate::rt_approvals::scripted(a, line) {
                return refused;
            }
            let handle = with_pending(a, |p, _| p.agent) as i64;
            let name = with_agent(handle as usize, |s| s.guard.settings.name.clone());
            let key = crate::rt_journal::call_key_of(handle, &name);
            let step = with_pending(a, |p, s| s.guard.step(&mut p.check, key.as_deref()));
            match step {
                Step::Done(refused) => {
                    crate::rt_replays::asking(false);
                    if !refused {
                        with_pending(a, |p, s| s.guard.start(&mut p.check));
                    }
                    return i64::from(refused);
                }
                Step::Wait => {
                    // A replayed event that gets here lets `start` return.
                    crate::rt_replays::asking(true);
                    let next = std::time::Instant::now() + std::time::Duration::from_secs(1);
                    crate::rt_waits::sleep_until(next, line);
                    // Cancelled (the program ends): the handler returns at
                    // once, its event unfinished (`passes/src/cancel.rs`).
                    if crate::rt_tasks::CANCELLING.get() {
                        crate::rt_replays::asking(false);
                        return 0;
                    }
                }
            }
        },
        RtOp::AgentReason => {
            let why = with_pending(a, |p, _| p.check.refused.clone().unwrap_or_default());
            new_text(&why, type_of(code))
        }
        RtOp::AgentDone => {
            in_call(|n| n.saturating_sub(1));
            let pending = PENDING.lock().unwrap_or_else(|e| e.into_inner())[a as usize].take();
            let Some(p) = pending else {
                return 0;
            };
            let hidden = gives_secret(p.agent, &p.check.call);
            let result = match b {
                1 if hidden => "ok <secret>".to_string(),
                0 => format!("denied: {}", p.check.refused.clone().unwrap_or_default()),
                1 => match first(c) {
                    None => "ok".to_string(),
                    Some((v, t)) => format!("ok {}", display(v, t, true)),
                },
                _ => match first(c) {
                    Some((e, t)) => format!("error {}", display(e, t, true)),
                    None => "error".to_string(),
                },
            };
            if c != 0 {
                release(c);
            }
            let mut p = p;
            if p.check.call == "Ai.ask"
                && let Some((shown, took)) = LAST_ASK.with(|l| l.borrow_mut().take())
            {
                // A cost that isn't known counts as 0 (spec 8.3).
                let zero = kavach_runtime_core::Decimal::from_int(0);
                p.check
                    .cost(shown.cost.as_ref().map_or(zero, |s| s.dollars));
                p.check.model = Some(shown);
                p.check.took(took);
            }
            with_agent(p.agent, |s| {
                match b {
                    1 => s.guard.record(&p.check),
                    2 => s.guard.unrecord(&p.check),
                    _ => {}
                }
                s.guard.audit(&p.check, &result);
            });
            0
        }
        _ => 0,
    }
}

/// Whether agent `handle`'s capability call or handler `name` gives a
/// secret (`-> secret T`, spec 8.7).
pub(crate) fn gives_secret(handle: usize, name: &str) -> bool {
    with_agent(handle, |s| {
        s.calls.iter().any(|m| m.gives_secret && m.name == name)
    })
}

pub fn with_agent<R>(handle: usize, f: impl FnOnce(&mut Started) -> R) -> R {
    let mut started = STARTED.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut started[handle])
}

/// `f` on the call being checked `id` and its agent's guard.
pub(crate) fn with_pending<R>(id: i64, f: impl FnOnce(&mut Pending, &mut Started) -> R) -> R {
    let mut all = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    let p = all[id as usize].as_mut().expect("a call being checked");
    let mut started = STARTED.lock().unwrap_or_else(|e| e.into_inner());
    f(p, &mut started[p.agent])
}

/// A guard from the description the compiler wrote (`lower_agents.rs`).
/// A signing key that can't be used stops the program at `line`.
fn start(description: &str, line: i32) -> Started {
    let tree = json::parse(description, &json::Limits::default()).unwrap_or(Tree::Null);
    let field = |name: &str| match &tree {
        Tree::Object(fs) => fs.iter().find(|(k, _)| k == name).map(|(_, v)| v),
        _ => None,
    };
    let text = |t: Option<&Tree>| match t {
        Some(Tree::Text(s)) => Some(s.clone()),
        _ => None,
    };
    let list = |t: Option<&Tree>| match t {
        Some(Tree::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    let mode = match text(field("mode")).as_deref() {
        Some("observe") => Mode::Observe,
        Some("suggest") => Mode::Suggest,
        _ => Mode::Enforce,
    };
    let settings = Settings {
        name: text(field("name")).unwrap_or_default(),
        mode,
        audit: text(field("audit")).map(Into::into),
        audit_json: matches!(field("audit_json"), Some(Tree::Bool(true))),
        otlp: match field("otlp") {
            Some(Tree::Array(parts)) => match &parts[..] {
                [Tree::Text(endpoint), Tree::Text(service)] => {
                    if let Some(finish) = AUDIT_FINISH.get() {
                        crate::rt_end::at_exit(*finish);
                    }
                    Some((endpoint.clone(), service.clone()))
                }
                _ => None,
            },
            _ => None,
        },
        // The audit log's chain's key (decision 0186).
        signing_key: text(field("audit_key")).map(|var| {
            kavach_runtime_core::agents::signing_key(&var)
                .unwrap_or_else(|why| crate::rt::panic_with(&why, line))
        }),
        state: text(field("state")).map(Into::into),
        under_way: UnderWay::named(&text(field("under_way")).unwrap_or_default()),
    };
    let rules = list(field("rules"))
        .iter()
        .map(|r| {
            let parts = list(Some(r));
            let target = text(parts.first()).unwrap_or_default();
            let expr = text(parts.get(1)).unwrap_or_default();
            Rule::new(&target, &expr, text(parts.get(2)).as_deref())
        })
        .collect();
    let approvals = list(field("approvals"))
        .iter()
        .map(|a| text(Some(a)).unwrap_or_default())
        .collect();
    let calls = list(field("calls"))
        .iter()
        .map(|c| {
            let parts = list(Some(c));
            let params = list(parts.get(1))
                .iter()
                .map(|p| {
                    let pair = list(Some(p));
                    let secret = matches!(pair.get(1), Some(Tree::Bool(true)));
                    (text(pair.first()).unwrap_or_default(), secret)
                })
                .collect();
            Called {
                name: text(parts.first()).unwrap_or_default(),
                params,
                gives_secret: matches!(parts.get(2), Some(Tree::Bool(true))),
            }
        })
        .collect();
    Started {
        guard: Guard::new(settings, rules),
        calls,
        approvals,
    }
}

/// A new task runs inside the agent that spawned it (spec 8.3): the
/// running agent, with a reference for the task.
/// Puts `agents` in place of this thread's running agents, giving those:
/// tasks switching on one thread keep their own (`rt_coroutines.rs`).
pub(crate) fn swap_agents(agents: Vec<Inside>) -> Vec<Inside> {
    RUNNING.with(|r| std::mem::replace(&mut *r.borrow_mut(), agents))
}

pub(crate) fn inherited() -> Option<Inside> {
    let (p, kind, event, calls, _) = RUNNING.with(|r| r.borrow().last().copied())?;
    retain(p);
    Some((p, kind, event, calls, true))
}

/// The task's thread starts inside `agent`.
pub(crate) fn inherit(agent: Option<Inside>) {
    if let Some(a) = agent {
        RUNNING.with(|r| r.borrow_mut().push(a));
    }
}

/// The task has ended: its agents are let go of.
pub(crate) fn leave() {
    while let Some((p, ..)) = RUNNING.with(|r| r.borrow_mut().pop()) {
        release(p);
    }
}

// The group's runtime entry (`RtOp::entry`, decision 0024).
crate::rt_data::entry!(kv_rt_agents, |op, a, b, c, code, line| {
    match op {
        RtOp::AgentRun => crate::rt_events::run(a, b, c, line),
        _ => agent_op(op, a, b, c, code, line),
    }
});

/// The events agent `handle`'s journal set aside when it was opened, in
/// its audit log (decision 0073).
/// A line `text` in agent `handle`'s audit log.
pub(crate) fn note(handle: i64, text: &str) {
    with_agent(handle as usize, |s| {
        let _ = s.guard.note(text);
    });
}

/// The name of agent `handle`.
pub(crate) fn name_of(handle: i64) -> String {
    with_agent(handle as usize, |s| s.guard.settings.name.clone())
}

pub(crate) fn note_set_aside(handle: i64, events: &[kavach_runtime_core::journal::SetAside]) {
    if !events.is_empty() {
        with_agent(handle as usize, |s| s.guard.set_aside(events));
    }
}
