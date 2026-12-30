// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chains joined into one loop (spec 6.1, decision 0177). For each step
//! of a chain over a list or a range (`map`, `filter`, `flat_map`,
//! `enumerate`, and the methods that read it: `sum`, `count`, `any`, …),
//! whether it is loud and whether it can fail or panic. It is one answer,
//! which the interpreter and native code both read, so both join the same
//! chains. When in doubt a step is loud, or can fail: such a chain runs as
//! written, which is always right.

use crate::cap_parts::{Outside, caps_of};
use crate::capabilities::Need;
use crate::capabilities::NeedAt;
use crate::checker::Checker;
use crate::streams::STREAM_SLICE;
use crate::ty::Ty;
use kavach_ast::{Arg, BinaryOp, Expr, ExprKind, StrPart, UnaryOp};
use kavach_resolver::{DefId, DefKind};
use std::collections::{BTreeSet, HashMap, HashSet};

/// One step of a chain, by its call's span.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    /// It does more than compute: it uses a capability, logs, reads the
    /// clock or random numbers, changes a `Shared`, uses a channel, or
    /// starts or waits for a task (spec 6.1).
    pub loud: bool,
    /// It can fail or panic.
    pub risky: bool,
}

/// The steps a chain is made of: each gives a list.
pub const STEPS: [&str; 4] = ["map", "filter", "flat_map", "enumerate"];

/// The methods that read a chain's items and give one value.
pub const READS: [&str; 9] = [
    "sum",
    "count",
    "any",
    "all",
    "find",
    "find_index",
    "find_last_index",
    "for_each",
    "fold",
];

/// The methods that read a chain of whole numbers whose steps are all
/// quiet and safe as one loop too ([`quiet_chain`]).
pub const QUIET_READS: [&str; 4] = ["min", "max", "contains", "index_of"];

/// A chain's steps, the last written first: each its call, its name and
/// its function, or for a slice `STREAM_SLICE` and its parts.
pub type ChainSteps<'a> = Vec<(&'a Expr, &'a str, Option<&'a Expr>)>;

/// The steps of chain `e` over a list or a range, and what they read,
/// when nothing can tell in which order they run: each is quiet and can't
/// fail or panic. So the chain may run item by item, whatever reads it: a
/// `for`, a slice or a method. `None` when `e` is no such chain. A slice
/// of the source itself is no step: cutting a list is quicker than
/// walking to its start.
pub fn quiet_chain<'a>(
    mut e: &'a Expr,
    noted: &HashMap<(u32, u32), Step>,
) -> Option<(ChainSteps<'a>, &'a Expr)> {
    let mut steps = Vec::new();
    loop {
        match &e.kind {
            ExprKind::Index { base, index } if written_slice(index) => {
                steps.push((e, STREAM_SLICE, Some(&**index)));
                e = base;
            }
            ExprKind::Call { callee, args, .. } => {
                let step = noted.get(&(e.span.start, e.span.end));
                let ExprKind::Field { base, name, .. } = &callee.kind else {
                    break;
                };
                let safe = step.is_some_and(|s| !s.loud && !s.risky);
                if !safe || !STEPS.contains(&name.name.as_str()) {
                    break;
                }
                steps.push((e, name.name.as_str(), args.first().map(|a| &a.value)));
                e = base;
            }
            _ => break,
        }
    }
    while steps.last().is_some_and(|s| s.1 == STREAM_SLICE) {
        e = steps.pop().map_or(e, |s| s.0);
    }
    (!steps.is_empty()).then_some((steps, e))
}

/// Whether slice `index` is one a loop can take as it goes: its ends are
/// written numbers from 0 up, and its step one from 1 up.
pub fn written_slice(index: &Expr) -> bool {
    let ExprKind::Part { start, end, step } = &index.kind else {
        return false;
    };
    let from = |x: &Option<Box<Expr>>, low: u64| {
        (x.as_deref()).is_none_or(
            |x| matches!(x.kind, ExprKind::Int(n) if n >= low && i64::try_from(n).is_ok()),
        )
    };
    from(start, 0) && from(end, 0) && from(step, 1)
}

/// What a step's function is, noted while checking; settled into a
/// [`Step`] once capabilities are known.
#[derive(Clone, Debug)]
pub(crate) enum StepFn {
    /// `enumerate()`: no function.
    Nothing,
    /// A lambda: its body's span, and whether its body can fail or panic.
    Lambda((u32, u32), bool),
    /// A function named directly.
    Named(DefId),
    /// Any other function value: loud and risky, as nothing is known.
    Other,
}

impl Checker<'_> {
    /// Notes call `e`, `recv.name(args)`, as a chain's step when it is one
    /// of a list's.
    pub(crate) fn note_chain_step(&mut self, e: &Expr, recv: &Ty, name: &str, args: &[Arg]) {
        let Ty::List(item) = recv else {
            return;
        };
        if args.iter().any(|a| a.name.is_some()) {
            return;
        }
        let whole = || matches!(self.inf.resolve(item), Ty::Prim(p) if p.is_int());
        let f = match (name, args) {
            // Marked so that the chain before it is looked at.
            ("min" | "max", []) | ("contains" | "index_of", [_]) if whole() => StepFn::Other,
            ("enumerate", []) => StepFn::Nothing,
            ("fold", [_, a]) => self.step_fn(&a.value),
            (n, [a]) if STEPS.contains(&n) || READS.contains(&n) => self.step_fn(&a.value),
            _ => return,
        };
        // A sum adds, which may overflow, whatever its function does.
        let f = match f {
            StepFn::Lambda(body, risky) => StepFn::Lambda(body, risky || name == "sum"),
            f => f,
        };
        self.chain_fns.push(((e.span.start, e.span.end), f));
    }

    fn step_fn(&self, f: &Expr) -> StepFn {
        match &f.kind {
            ExprKind::Lambda { body, .. } | ExprKind::DotLambda(body) => {
                StepFn::Lambda((body.span.start, body.span.end), !self.safe(body))
            }
            ExprKind::Name(id) => match self.res.uses.get(&id.span.start) {
                Some(&d) if matches!(self.res.defs[d].kind, DefKind::Fn) => StepFn::Named(d),
                _ => StepFn::Other,
            },
            _ => StepFn::Other,
        }
    }

    /// Whether `e` surely neither fails nor panics: it only reads names,
    /// fields and literals, compares, and divides by a constant.
    fn safe(&self, e: &Expr) -> bool {
        let own_op = |a: &Expr, b: &Expr| self.user_ops.contains_key(&(a.span.start, b.span.end));
        match &e.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::None
            | ExprKind::Name(_)
            | ExprKind::It
            | ExprKind::SelfValue => true,
            ExprKind::Str(parts) => parts.iter().all(|p| matches!(p, StrPart::Text(_))),
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => self.safe(base),
            ExprKind::Unary(UnaryOp::Not, x) => self.safe(x),
            ExprKind::Tuple(xs) | ExprKind::List(xs) => xs.iter().all(|x| self.safe(x)),
            ExprKind::Binary(op, a, b) => {
                let compares = matches!(
                    op,
                    BinaryOp::Eq
                        | BinaryOp::NotEq
                        | BinaryOp::Lt
                        | BinaryOp::Le
                        | BinaryOp::Gt
                        | BinaryOp::Ge
                        | BinaryOp::And
                        | BinaryOp::Or
                );
                // `i % 7`: a constant other than 0 (and -1, which isn't
                // written as one number) can't fail.
                let by_constant = matches!(op, BinaryOp::Rem | BinaryOp::Div)
                    && matches!(b.kind, ExprKind::Int(n) if n != 0);
                (compares || by_constant) && !own_op(a, b) && self.safe(a) && self.safe(b)
            }
            ExprKind::Compare(first, links) => {
                let mut left = &**first;
                for (_, x) in links {
                    if own_op(left, x) || !self.safe(x) {
                        return false;
                    }
                    left = x;
                }
                self.safe(first)
            }
            _ => false,
        }
    }

    /// Marks the function and the lambdas being checked as loud: the code
    /// here does more than compute (spec 6.1).
    pub(crate) fn note_loud(&mut self) {
        for l in &self.lambdas {
            self.loud_lambdas.insert((l.start, l.end));
        }
        if let Some(f) = self.current_fn {
            self.loud_fns.insert(f);
        }
    }

    /// Settles each noted step, once every function's capabilities are
    /// known: `effective` uses, `needs` what each function calls.
    pub(crate) fn settle_chain_steps(
        &mut self,
        effective: &HashMap<DefId, BTreeSet<String>>,
        outside: &HashMap<Outside, Vec<NeedAt>>,
        needs: &HashMap<DefId, Vec<NeedAt>>,
    ) {
        // Loud: by what it does itself, by the capabilities it uses, by
        // reading the clock, or through the functions it calls.
        let mut loud: HashSet<DefId> = std::mem::take(&mut self.loud_fns);
        loud.extend(self.reads_clock.iter().copied());
        loud.extend(
            (effective.iter())
                .filter(|(_, c)| !c.is_empty())
                .map(|(d, _)| *d),
        );
        loop {
            let before = loud.len();
            for (f, ns) in needs {
                if !loud.contains(f)
                    && ns
                        .iter()
                        .any(|n| matches!(n.need, Need::Fn(g) if loud.contains(&g)))
                {
                    loud.insert(*f);
                }
            }
            if loud.len() == before {
                break;
            }
        }
        let loud_need = |n: &Need| match n {
            Need::Fn(g) => loud.contains(g),
            n => !caps_of(n, effective, outside, 0).is_empty(),
        };
        for (call, f) in std::mem::take(&mut self.chain_fns) {
            let step = match f {
                StepFn::Nothing => Step::default(),
                StepFn::Lambda(body, risky) => Step {
                    loud: self.loud_lambdas.contains(&body)
                        || (self.lambda_needs.get(&body))
                            .is_some_and(|ns| ns.iter().any(loud_need)),
                    risky,
                },
                StepFn::Named(d) => Step {
                    loud: loud.contains(&d),
                    risky: true,
                },
                StepFn::Other => Step {
                    loud: true,
                    risky: true,
                },
            };
            self.chain_steps.insert(call, step);
        }
    }
}
