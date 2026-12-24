// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The guard on every capability call an agent's handler makes (spec 8.3,
//! "The order of the checks"): its limits, with totals over rolling
//! windows, then its approvals, as the agent's mode says (8.5). The
//! bookkeeping (totals, the state file, asking a person, the audit log of
//! 8.6) is `kavach_runtime_core::agents`, which native code uses too;
//! here the rules are evaluated.

use crate::agents::Running;
use crate::interp::{Frame, Interp};
use crate::value::{Flow, Value};
use kavach_ast::{AgentMember, Expr, Span};
use kavach_checker::Prim;
use kavach_resolver::{DefId, DefKind};
use kavach_runtime_core::Decimal;
use kavach_runtime_core::agents::costs::Price;
use kavach_runtime_core::agents::{Check, Num, Rule, Step, covers};

/// An `ask`'s models, for a `cost` rule (spec 8.3): each one's name,
/// `max_tokens` and price, in the order they are tried.
pub(crate) type Priced = Vec<(String, i64, Option<Price>)>;

/// How often an `ask` waiting for those under way looks again (spec 8.3).
const UNDER_WAY_LOOK: std::time::Duration = std::time::Duration::from_millis(20);

/// The code of one limit rule: its expression and the parameters it names.
#[derive(Debug)]
pub(crate) struct RuleCode<'a> {
    expr: &'a Expr,
    params: Vec<(DefId, String)>,
}

/// One `approve … when … by … within …`.
#[derive(Debug)]
pub(crate) struct Approval<'a> {
    target: String,
    when: &'a Expr,
    by: &'a Expr,
    within: Option<&'a Expr>,
    params: Vec<(DefId, String)>,
}

/// While a limit rule is checked: the totals before this call, and what
/// `sum(…)` adds for it (spec 8.3).
#[derive(Debug, Default)]
pub(crate) struct Totals<'a> {
    pub(crate) sum: Option<Value<'a>>,
    pub(crate) count: i128,
    pub(crate) added: Option<Value<'a>>,
    /// Whether the rule used `sum` or `count`: only then are its calls
    /// kept (a rule on single calls needs no history).
    pub(crate) used: bool,
    /// Whether it read `tokens`: then each call adds what it took.
    pub(crate) tokens: bool,
    /// What `tokens` reads: the window's `ask`s, with those under way
    /// counted as the settings say (`Guard::tokens`).
    pub(crate) tokens_now: i128,
    /// Whether it read `cost`, and what `cost` reads (`Guard::cost`).
    pub(crate) cost: bool,
    pub(crate) cost_now: Option<Decimal>,
    /// Whether it read `held`, and the calls under way it reads.
    pub(crate) held: bool,
    pub(crate) held_now: i128,
    /// The rule, as its report shows it, for an overflow's panic.
    pub(crate) shown: String,
}

fn value_of<'a>(n: Num) -> Value<'a> {
    match n {
        Num::Int(i) => Value::Int(i128::from(i), Prim::Int),
        Num::Float(f) => Value::Float(f),
        Num::Decimal(d) => Value::Decimal(d),
    }
}

fn num_of(v: &Value<'_>) -> Option<Num> {
    match v {
        Value::Int(n, _) => i64::try_from(*n).ok().map(Num::Int),
        Value::Float(f) => Some(Num::Float(*f)),
        Value::Decimal(d) => Some(Num::Decimal(*d)),
        _ => None,
    }
}

impl<'a> Interp<'a> {
    /// The parameters used in `e`: the definitions the resolver gave the
    /// limited method's parameters inside a `limit` or `approve`.
    fn rule_params(&self, e: &Expr) -> Vec<(DefId, String)> {
        let mut out: Vec<(DefId, String)> = Vec::new();
        for (&start, &def) in &self.c.resolution.uses {
            let d = &self.c.resolution.defs[def];
            let inside = e.span.start <= start && start < e.span.end;
            let param = d.kind == DefKind::Param && d.span.is_none();
            if inside && param && !out.iter().any(|(x, _)| *x == def) {
                out.push((def, d.name.clone()));
            }
        }
        out
    }

    /// The rules (for the guard, and their code) and the approvals of an
    /// agent's declaration.
    #[allow(clippy::type_complexity)]
    pub(crate) fn guards(
        &self,
        members: &'a [AgentMember],
    ) -> (Vec<Rule>, Vec<RuleCode<'a>>, Vec<Approval<'a>>) {
        let (mut rules, mut code, mut approvals) = (Vec::new(), Vec::new(), Vec::new());
        for m in members {
            match m {
                AgentMember::Limit { target, rules: rs } => {
                    for r in rs {
                        let per = r.per.as_ref().map(|p| p.name.as_str());
                        rules.push(Rule::new(
                            &self.c.resolution.cap_path_key(&target.segments),
                            &self.source_of(&r.expr),
                            per,
                        ));
                        code.push(RuleCode {
                            expr: &r.expr,
                            params: self.rule_params(&r.expr),
                        });
                    }
                }
                AgentMember::Approve {
                    target,
                    when,
                    by,
                    within,
                } => approvals.push(Approval {
                    target: self.c.resolution.cap_path_key(&target.segments),
                    when,
                    by,
                    within: within.as_ref(),
                    params: self.rule_params(when),
                }),
                _ => {}
            }
        }
        (rules, code, approvals)
    }

    /// Each `approve` of `agent`, as written, for the report of its
    /// exploration (spec 11.6).
    pub(crate) fn approval_texts(&self, approvals: &[Approval<'a>]) -> Vec<String> {
        (approvals.iter())
            .map(|a| {
                let (when, by) = (self.source_of(a.when), self.source_of(a.by));
                format!("approve {} when {when} by {by}", a.target)
            })
            .collect()
    }

    /// Evaluates `e` with the call's arguments bound to `params`.
    fn with_args(
        &mut self,
        e: &'a Expr,
        params: &[(DefId, String)],
        args: &[(String, Value<'a>)],
    ) -> Result<Value<'a>, Flow<'a>> {
        let mut vars = crate::vars::Vars::default();
        for (def, name) in params {
            if let Some((_, v)) = args.iter().find(|(n, _)| n == name) {
                vars.insert(*def, v.clone());
            }
        }
        self.frames.push(Frame {
            vars,
            self_value: None,
            its: Vec::new(),
            spawned: Vec::new(),
            returned: None,
            generics: std::collections::HashMap::new(),
            site: None,
        });
        let v = self.eval(e);
        self.frames.pop();
        v
    }

    /// The text of `e` as written.
    fn source_of(&self, e: &Expr) -> String {
        self.c.src[e.span.start as usize..e.span.end as usize].to_string()
    }

    /// Steps 3 and 4 for one call (`call` is `Cap.method`, `shown` the call
    /// as the audit log writes it, `bound` the most an `ask` can take,
    /// `priced` its prompt's bytes and its models' prices). One that passes
    /// counts from now when it `starts`, so a crash while it runs can't
    /// leave it uncounted (decision 0062). Its limits are checked again
    /// when another call started meanwhile (decision 0313).
    pub(crate) fn check_call(
        &mut self,
        agent: &Running<'a>,
        (call, shown, bound): (&str, &str, i64),
        priced: Option<(usize, &Priced)>,
        args: &[(String, Value<'a>)],
        starts: bool,
        span: Span,
    ) -> Result<Check, Flow<'a>> {
        let mut c = agent.guard.borrow().begin(call, shown);
        // Exploring the agent (spec 11.6): each call needs an audit entry.
        // One of an agent that its handler started is in that one's log.
        let scene = self.scene.clone().filter(|_| self.running.len() == 1);
        if let Some(scene) = &scene {
            scene.borrow_mut().checked += 1;
        }
        c.bound = bound;
        if let Some((bytes, models)) = priced {
            c.priced(bytes, models);
        }
        self.check_limits(agent, &mut c, args, span)?;
        if c.refused.is_none() {
            self.check_approvals(agent, &mut c, args, span)?;
        }
        while starts && c.refused.is_none() && !agent.guard.borrow_mut().start(&mut c) {
            self.check_limits(agent, &mut c, args, span)?;
        }
        Ok(c)
    }

    /// Step 3: the rules that cover the call, until one refuses it.
    fn check_limits(
        &mut self,
        agent: &Running<'a>,
        c: &mut Check,
        args: &[(String, Value<'a>)],
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let scene = self.scene.clone().filter(|_| self.running.len() == 1);
        let covering = agent.guard.borrow().rules_for(&c.call);
        for i in covering {
            loop {
                let (sum, count) = agent.guard.borrow_mut().totals(i);
                let tokens_now = agent.guard.borrow_mut().tokens(i, c);
                let cost_now = agent.guard.borrow_mut().cost(i, c);
                let held_now = agent.guard.borrow().held(i);
                let shown = {
                    let g = agent.guard.borrow();
                    format!("limit {}: {}", g.rules[i].target, g.rules[i].text)
                };
                self.totals = Some(Totals {
                    sum: sum.map(value_of),
                    count: i128::from(count),
                    added: None,
                    used: false,
                    tokens: false,
                    tokens_now: i128::from(tokens_now),
                    cost: false,
                    cost_now: Some(cost_now),
                    held: false,
                    held_now: i128::from(held_now),
                    shown,
                });
                let code = &agent.rules[i];
                let ok = self.with_args(code.expr, &code.params, args);
                let totals = self.totals.take().unwrap_or_default();
                let ok = ok? == Value::Bool(true);
                let added = totals.added.as_ref().and_then(num_of);
                if totals.tokens && !c.tokens.contains(&i) {
                    c.tokens.push(i);
                }
                if totals.cost && !c.costs.contains(&i) {
                    c.costs.push(i);
                }
                if totals.held && !c.holds.contains(&i) {
                    c.holds.push(i);
                }
                // `ask`s under way that may leave room: wait for their
                // answers, then check again (spec 8.3).
                if !ok && agent.guard.borrow().waits_for_asks(c, i) {
                    let next = std::time::Instant::now() + UNDER_WAY_LOOK;
                    self.sleep_until(next, span)?;
                    continue;
                }
                // Exploring the agent (spec 11.6): what each rule allowed.
                if let Some(scene) = &scene {
                    scene.borrow_mut().rule_checked(i, ok);
                }
                if agent.guard.borrow().limit(c, i, ok, totals.used, added) {
                    return Ok(());
                }
                break;
            }
        }
        Ok(())
    }

    /// Step 4: who must approve, each whose condition holds in turn.
    fn check_approvals(
        &mut self,
        agent: &Running<'a>,
        c: &mut Check,
        args: &[(String, Value<'a>)],
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let scene = self.scene.clone().filter(|_| self.running.len() == 1);
        for (k, a) in agent.approvals.iter().enumerate() {
            if !covers(&a.target, &c.call) {
                continue;
            }
            if self.with_args(a.when, &a.params, args)? == Value::Bool(true) {
                let by = self.eval(a.by)?.display();
                let label = format!("{by} ({})", self.source_of(a.when));
                if let Some(scene) = &scene {
                    scene.borrow_mut().asked.push((k, label));
                }
                // `within d`: the `Duration`'s `ms`.
                let within = match a.within {
                    Some(w) => match self.eval(w)? {
                        Value::Record { fields, .. } => match fields.first().map(|f| &f.value) {
                            Some(Value::Int(ms, _)) => i64::try_from(*ms).ok(),
                            _ => None,
                        },
                        _ => None,
                    },
                    None => None,
                };
                agent
                    .guard
                    .borrow()
                    .need(c, &by, &self.source_of(a.when), within);
            }
        }
        // A `test` block's `approvals: [yes, no]` (spec 11.8): each request
        // takes the next answer; one after the last is a panic.
        if let Some(script) = self.approval_script.clone() {
            let mut script = script.borrow_mut();
            (agent.guard.borrow()).step_answered(c, |_| script.answer());
            if let Some(why) = script.ran_out() {
                return Err(self.panic(why, span));
            }
            return Ok(());
        }
        // A dry run asks no one (spec 8.5): each request is refused.
        if self.dry_run && !self.testing {
            use kavach_runtime_core::agents::Answered;
            (agent.guard.borrow()).step_answered(c, |_| Answered::Rejected);
            return Ok(());
        }
        // Exploring the agent (spec 11.6): each request answered by the
        // scenario, a timed-out one moving the clock past its deadline.
        if let Some(scene) = self.scene.clone() {
            let (_, waited) = agent
                .guard
                .borrow()
                .step_answered(c, |l| scene.borrow_mut().answer(l));
            self.move_clock(agent, waited);
            return Ok(());
        }
        // A request a person answers later (decision 0072): looked at each
        // second, while other tasks run.
        let key = self.call_key();
        let mut asked = false;
        while agent.guard.borrow().step(c, key.as_deref()) == Step::Wait {
            // A replayed event that gets here lets `start` return (0072).
            if !asked {
                self.handles.asking.borrow_mut().push(self.task);
                asked = true;
            }
            let next = std::time::Instant::now() + std::time::Duration::from_secs(1);
            let slept = self.sleep_until(next, span);
            if slept.is_err() {
                self.handles.asking.borrow_mut().retain(|t| *t != self.task);
            }
            slept?;
        }
        if asked {
            self.handles.asking.borrow_mut().retain(|t| *t != self.task);
        }
        Ok(())
    }
}
