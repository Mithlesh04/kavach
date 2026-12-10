// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Arithmetic that always panics (spec 1.8): a whole-number division or
//! remainder by a `0` the compiler knows, and `+`, `-` or `*` of values
//! it knows (literals, `const`s set to them, and `let`s where nothing may
//! have changed them, `always_panics/lets.rs`) whose result doesn't fit
//! the type. Each is a compile error, with the message the run would
//! give. Literals alone are checked as constants already (`constants.rs`).
//! So is an index outside a list whose length is known; and `/` between
//! two whole literals that don't divide evenly gets a warning.
//! A call whose known arguments break a `require` always panics too, as
//! does a known result that breaks an `ensure` (spec 7.7,
//! `always_panics/contracts.rs`), and `.unwrap()` on a value known to be
//! `none`. So are a unary `-`, `**` and a shift of known values that
//! always panic (`always_panics/powers.rs`). Other number types' are in
//! `always_panics/numbers.rs`, with a `Duration` unit (`n.days`) whose
//! milliseconds don't fit in an `Int`.

use crate::checker::Checker;
use crate::constants::fits;
use crate::ty::{Prim, SizeKind, Ty};
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_expr, walk_item, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use num_bigint::{BigInt, Sign};
use std::collections::{HashMap, HashSet};

const UNWRAP_NONE: &str = "this always panics: `.unwrap()` on `none`. Handle `none` with `if let`, `match` or `?? default` (spec 1.8)";

const DIVIDE_BY_ZERO: &str =
    "this always panics: division by zero. Divide by something that can't be 0 (spec 1.8)";

impl Checker<'_> {
    pub(crate) fn check_always_panics(&mut self, file: &File) {
        let types = self
            .expr_types
            .iter()
            .map(|(s, t)| ((s.start, s.end), self.defaulted(t)))
            .collect();
        let mut found = Known {
            checker: self,
            types,
            consts: HashMap::new(),
            lets: HashMap::new(),
            frozen: HashSet::new(),
            ranges: HashMap::new(),
            inout_fns: HashSet::new(),
            lists: HashMap::new(),
            contracts: HashMap::new(),
            std_contracts: HashMap::new(),
            known_calls: Vec::new(),
            errors: Vec::new(),
            warnings: Vec::new(),
        };
        found.contracts = contracts::contracts(&found, file);
        found.inout_fns = contracts::inout_fns(&found, file);
        found.std_contracts = std_contracts::std_contracts(&found, file);
        for item in &mut file.clone().items {
            // A function can't rely on what top-level code set.
            if !matches!(item.kind, ItemKind::Stmt(_)) {
                found.lets.clear();
            }
            walk_item(&mut found, item);
        }
        found.lets.clear();
        found.results_against_ensures(file);
        let errors = std::mem::take(&mut found.errors);
        let warnings = std::mem::take(&mut found.warnings);
        let known_calls = std::mem::take(&mut found.known_calls);
        self.known_calls.extend(known_calls);
        for (span, message) in errors {
            self.error(span, Code::AlwaysFails, message);
        }
        for (span, message) in warnings {
            self.warn(span, Code::Check, &message);
        }
    }
}

struct Known<'c, 'r> {
    checker: &'c Checker<'r>,
    types: HashMap<(u32, u32), Ty>,
    /// The `const`s set to a value the compiler knows.
    consts: HashMap<DefId, Holds>,
    /// The `let`s whose value is known here.
    lets: HashMap<DefId, Holds>,
    /// The `let`s set in code that may not run, around what is visited.
    frozen: HashSet<DefId>,
    /// The variables of the known loops around what is visited, each with
    /// its first and last value, while what is visited always runs.
    ranges: HashMap<DefId, (BigInt, BigInt)>,
    /// The functions with an `inout` parameter (spec 3.9).
    inout_fns: HashSet<DefId>,
    /// The `const`s set to a list literal, with its length.
    lists: HashMap<DefId, usize>,
    /// What calls of functions with a `require` are checked against.
    contracts: HashMap<DefId, contracts::Contract>,
    /// The standard library's functions with a `require`, which the
    /// interpreter checks (`std_contracts.rs`), and the calls it checks.
    std_contracts: HashMap<DefId, std_contracts::StdContract>,
    known_calls: Vec<KnownCall>,
    errors: Vec<(Span, String)>,
    warnings: Vec<(Span, String)>,
}

/// A value the compiler knows.
#[derive(Clone)]
enum Holds {
    Whole(BigInt),
    /// A number literal with a point, exactly (`numbers.rs`).
    Exact(numbers::Exact),
    Nothing,
}

impl Holds {
    fn whole(&self) -> Option<&BigInt> {
        match self {
            Holds::Whole(n) => Some(n),
            Holds::Exact(_) | Holds::Nothing => None,
        }
    }
}

mod contracts;
mod help;
mod lets;
mod numbers;
mod powers;
mod rounds;
mod std_contracts;

use help::Written;
pub use help::widened;
pub use std_contracts::KnownCall;

impl Known<'_, '_> {
    /// The value of `e` when the compiler knows it: whole-number literals
    /// and known `const`s, joined by `+ - *` and a minus, and converted to
    /// a whole-number type they fit (`Int8(i)`).
    fn value(&self, e: &Expr) -> Option<BigInt> {
        match &e.kind {
            ExprKind::Int(n) => Some(BigInt::from(*n)),
            ExprKind::Name(id) => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                let known = self.consts.get(d).or_else(|| self.lets.get(d))?;
                known.whole().cloned()
            }
            ExprKind::Unary(UnaryOp::Neg, x) => Some(-self.value(x)?),
            ExprKind::Call { callee, args, .. } => self.converted(callee, args),
            ExprKind::Binary(op, l, r) => {
                let (a, b) = (self.value(l)?, self.value(r)?);
                Some(match op {
                    BinaryOp::Add => a + b,
                    BinaryOp::Sub => a - b,
                    BinaryOp::Mul => a * b,
                    _ => return None,
                })
            }
            _ => None,
        }
    }

    /// What `e` holds when the compiler knows it: a whole number as
    /// `value` gives it, or `none`.
    fn holds(&self, e: &Expr) -> Option<Holds> {
        if self.is_none(e) {
            return Some(Holds::Nothing);
        }
        (self.value(e).map(Holds::Whole)).or_else(|| self.decimal_literal(e))
    }

    /// Whether `e` is known to be `none`.
    fn is_none(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::None => true,
            ExprKind::Name(id) => {
                let Some(d) = self.checker.res.uses.get(&id.span.start) else {
                    return false;
                };
                let known = self.consts.get(d).or_else(|| self.lets.get(d));
                matches!(known, Some(Holds::Nothing))
            }
            _ => false,
        }
    }

    /// `x.unwrap()` with `x` known to be `none`.
    fn unwrap(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        if let ExprKind::Field {
            base,
            name,
            optional: false,
        } = &callee.kind
            && name.name == "unwrap"
            && args.is_empty()
            && self.is_none(base)
        {
            self.errors.push((e.span, UNWRAP_NONE.to_string()));
        }
    }

    /// `Int8(x)` of a known whole number `x` that fits the type: `x`. One
    /// that doesn't fit panics, which this doesn't claim to know.
    fn converted(&self, callee: &Expr, args: &[Arg]) -> Option<BigInt> {
        let (ExprKind::Name(id), [arg]) = (&callee.kind, args) else {
            return None;
        };
        let def = &self.checker.res.defs[*self.checker.res.uses.get(&id.span.start)?];
        if !matches!(def.kind, DefKind::Builtin) || arg.name.is_some() {
            return None;
        }
        let p = Prim::from_name(&def.name).filter(|p| p.is_int())?;
        self.value(&arg.value).filter(|v| fits(v, p))
    }

    /// The whole-number type of `e`, if it has one.
    fn whole(&self, e: &Expr) -> Option<Prim> {
        match self.types.get(&(e.span.start, e.span.end))? {
            Ty::Prim(p) if p.is_int() => Some(*p),
            _ => None,
        }
    }

    fn binary(&mut self, e: &Expr, op: BinaryOp, l: &Expr, r: &Expr) {
        if self.decimal_binary(e, op, l, r) {
            return;
        }
        let Some(p) = self.whole(e) else { return };
        if matches!(op, BinaryOp::Div | BinaryOp::Rem) {
            let b = self.value(r);
            if b.as_ref().is_some_and(|b| b.sign() == Sign::NoSign) {
                self.errors.push((e.span, DIVIDE_BY_ZERO.to_string()));
            } else if op == BinaryOp::Div {
                self.uneven(e, l, r);
            }
            return;
        }
        if matches!(op, BinaryOp::Pow | BinaryOp::Shl | BinaryOp::Shr) {
            return self.power_or_shift(e, p, op, l, r);
        }
        let names = |x: &Expr| crate::constants::const_int(x).is_none();
        if !matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul) || !(names(l) || names(r)) {
            return;
        }
        let (Some(a), Some(b)) = (self.value(l), self.value(r)) else {
            return;
        };
        self.arithmetic(e.span, p, op, (a, b), Written::Expr(l, r));
    }

    /// `a op b` of type `p`, for `+`, `-` or `*`, as `written`: its value,
    /// or an error at `span` when it doesn't fit.
    fn arithmetic(
        &mut self,
        span: Span,
        p: Prim,
        op: BinaryOp,
        (a, b): (BigInt, BigInt),
        written: Written,
    ) -> Option<BigInt> {
        // Only the innermost: an operand that overflows was reported.
        if !fits(&a, p) || !fits(&b, p) {
            return None;
        }
        let (v, sign) = match op {
            BinaryOp::Add => (&a + &b, "+"),
            BinaryOp::Sub => (&a - &b, "-"),
            BinaryOp::Mul => (&a * &b, "*"),
            _ => return None,
        };
        if fits(&v, p) {
            return Some(v);
        }
        let message = format!(
            "this always panics: integer overflow: {a} {sign} {b} doesn't fit in {} (spec 1.8)",
            p.name()
        );
        self.errors
            .push((span, with_help(message, p, op, &v, written)));
        None
    }
}

/// `message` with the help line of an overflow of a type smaller than
/// `Int` (spec 1.8), when it has one.
fn with_help(message: String, p: Prim, op: BinaryOp, v: &BigInt, written: Written) -> String {
    match help::help(p, op, v, written) {
        Some(help) => format!("{message}\nhelp: {help}"),
        None => message,
    }
}

impl Known<'_, '_> {
    /// `1 / 2`: two whole literals that don't divide evenly, so the
    /// fraction is lost (spec 1.8).
    fn uneven(&mut self, e: &Expr, l: &Expr, r: &Expr) {
        fn literal(x: &Expr) -> Option<BigInt> {
            match &x.kind {
                ExprKind::Int(n) => Some(BigInt::from(*n)),
                ExprKind::Unary(UnaryOp::Neg, x) => literal(x).map(|n| -n),
                _ => None,
            }
        }
        let (Some(a), Some(b)) = (literal(l), literal(r)) else {
            return;
        };
        if b.sign() == Sign::NoSign || (&a % &b).sign() == Sign::NoSign {
            return;
        }
        // `-7.div_floor(2)` would be `-(7.div_floor(2))`.
        let receiver = match a.sign() {
            Sign::Minus => format!("({a})"),
            _ => a.to_string(),
        };
        let message = format!(
            "`{a} / {b}` is `{}`: whole numbers divide to a whole number. Write `{a}.0 / {b}.0` for a fraction, or `{receiver}.div_floor({b})` when the whole part is meant (spec 1.8)",
            &a / &b
        );
        self.warnings.push((e.span, message));
    }

    /// `xs[i]` with an `i` outside a list whose length is known.
    fn index(&mut self, e: &Expr, base: &Expr, index: &Expr) {
        // `xs[-1]` is an error of its own, naming `xs[#1]` (spec 2.19).
        if let ExprKind::Unary(UnaryOp::Neg, x) = &index.kind
            && matches!(x.kind, ExprKind::Int(_))
        {
            return;
        }
        // A list whose length is in its type gets that type's message
        // (`size_checks.rs`, spec 2.2).
        if let Some(t) = self.checker.type_at(base.span)
            && let Ty::Sized(_, SizeKind::Len, _) = self.checker.inf.shallow_keep(&t)
        {
            return;
        }
        let len = match &base.kind {
            ExprKind::List(items) => items.len(),
            ExprKind::Name(id) => {
                let Some(d) = self.checker.res.uses.get(&id.span.start) else {
                    return;
                };
                let Some(&len) = self.lists.get(d) else {
                    return;
                };
                len
            }
            _ => return,
        };
        let Some(i) = self.value(index) else { return };
        if i.sign() != Sign::Minus && i < BigInt::from(len) {
            return;
        }
        let items = if len == 1 { "item" } else { "items" };
        self.errors.push((
            e.span,
            format!(
                "this always panics: index {i} is out of range: the list has {len} {items} (spec 1.8)"
            ),
        ));
    }
}

impl VisitMut for Known<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        let mut loop_var = None;
        let mut ranges_outside = None;
        let frozen = match &s.kind {
            StmtKind::For {
                pattern,
                iter,
                body,
                ..
            } => {
                match self.known_rounds(pattern, iter, body) {
                    Some(rounds) => {
                        self.accumulators(&rounds, body);
                        loop_var = rounds.var.map(|d| (d, (rounds.first, rounds.last)));
                    }
                    None => ranges_outside = Some(std::mem::take(&mut self.ranges)),
                }
                Some(self.enter(lets::MayNotRun::Stmt(s), None))
            }
            StmtKind::While { cond, .. } => {
                ranges_outside = Some(std::mem::take(&mut self.ranges));
                Some(self.enter(lets::MayNotRun::Stmt(s), Some(cond)))
            }
            _ => None,
        };
        let var = loop_var.map(|(d, r)| {
            self.ranges.insert(d, r);
            d
        });
        walk_stmt(self, s);
        if let Some(d) = var {
            self.ranges.remove(&d);
        }
        if let Some(ranges) = ranges_outside {
            self.ranges = ranges;
        }
        if let Some(frozen) = frozen {
            self.frozen = frozen;
        }
        match &s.kind {
            StmtKind::Let {
                mutable,
                pattern,
                value,
                ..
            } => {
                let PatternKind::Binding(id) = &pattern.kind else {
                    return;
                };
                let known = self.holds(value);
                let def = self.checker.decl.get(&id.span.start).copied();
                if *mutable {
                    if let (Some(v), Some(d)) = (known, def)
                        && !self.frozen.contains(&d)
                    {
                        self.lets.insert(d, v);
                    }
                    return;
                }
                if let (Some(v), Some(d)) = (known, def) {
                    self.consts.insert(d, v);
                }
                if let (ExprKind::List(items), Some(d)) = (&value.kind, def) {
                    self.lists.insert(d, items.len());
                }
            }
            StmtKind::Assign { target, op, value } => self.assign(s, target, *op, value),
            _ => {}
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        use lets::MayNotRun::Expr as Node;
        let frozen = match &e.kind {
            ExprKind::If { cond, .. } => Some(self.enter(Node(e), Some(cond))),
            ExprKind::IfLet { value, .. } => Some(self.enter(Node(e), Some(value))),
            ExprKind::Match { scrutinee, .. } => Some(self.enter(Node(e), Some(scrutinee))),
            ExprKind::Catch { .. } | ExprKind::Binary(BinaryOp::And | BinaryOp::Or, ..) => {
                Some(self.enter(Node(e), None))
            }
            _ => None,
        };
        // A lambda or a task runs later, if at all, with its own copy.
        let later = matches!(
            e.kind,
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Spawn(..)
        );
        let lets_outside = later.then(|| std::mem::take(&mut self.lets));
        // What may not run isn't checked for a loop's every round.
        let ranges_outside = (later || frozen.is_some()).then(|| std::mem::take(&mut self.ranges));
        // Unsafe code can reach a variable through a pointer.
        if matches!(e.kind, ExprKind::Unsafe(_)) {
            self.lets.clear();
        }
        walk_expr(self, e);
        if let Some(lets) = lets_outside {
            self.lets = lets;
        }
        if let Some(ranges) = ranges_outside {
            self.ranges = ranges;
        }
        if let Some(frozen) = frozen {
            self.frozen = frozen;
        }
        match &e.kind {
            ExprKind::Binary(op, l, r) => {
                self.each_round(|k| k.binary(e, *op, l, r));
                self.std_operator(e, *op, l, r);
            }
            ExprKind::Call { callee, args, .. } => {
                let before = self.errors.len();
                self.each_round(|k| k.call(e, callee, args));
                self.each_round(|k| k.builtin_require(e, callee, args));
                self.each_round(|k| k.conversion(e, callee, args));
                self.each_round(|k| k.int_method(e, callee, args));
                self.clamp(e, callee, args);
                if self.errors.len() == before && self.ranges.is_empty() {
                    self.std_call(e, callee, args);
                }
                self.unwrap(e, callee, args);
                self.after_call(callee, args);
            }
            ExprKind::Index { base, index } => self.each_round(|k| k.index(e, base, index)),
            ExprKind::Unary(UnaryOp::Neg, x) => self.each_round(|k| k.negate(e, x)),
            ExprKind::Field {
                base,
                name,
                optional: false,
            } => self.each_round(|k| k.unit(e, base, name)),
            _ => {}
        }
    }
}
