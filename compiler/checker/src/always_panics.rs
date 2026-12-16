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
//! `always_panics/contracts.rs`), making a record whose `invariant` known
//! fields break (`always_panics/makes.rs`), known text too long for its
//! `String<max: n>` (`always_panics/texts.rs`), and `.unwrap()` on a value known to be
//! `none`. So are a unary `-`, `**` and a shift of known values that
//! always panic (`always_panics/powers.rs`). Other number types' are in
//! `always_panics/numbers.rs`, with a `Duration` unit (`n.days`) whose
//! milliseconds don't fit in an `Int`.

use crate::checker::Checker;
use crate::constants::fits;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::visit::walk_item;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use num_bigint::{BigInt, Sign};
use std::cell::RefCell;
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
            contracts: HashMap::new(),
            std_contracts: HashMap::new(),
            records: HashMap::new(),
            hidden: Vec::new(),
            rates: HashMap::new(),
            known_calls: Vec::new(),
            written: RefCell::new(Vec::new()),
            errors: Vec::new(),
            warnings: Vec::new(),
        };
        found.contracts = contracts::contracts(&found, file);
        found.inout_fns = contracts::inout_fns(&found, file);
        found.std_contracts = std_contracts::std_contracts(&found, file);
        found.records = makes::records(&found, file);
        for item in &mut file.clone().items {
            // A function can't rely on what top-level code set.
            if !matches!(item.kind, ItemKind::Stmt(_)) {
                found.lets.clear();
            }
            walk_item(&mut found, item);
            let hidden = std::mem::take(&mut found.hidden);
            found.consts.extend(hidden);
        }
        found.lets.clear();
        found.results_against_ensures(file);
        let errors = std::mem::take(&mut found.errors);
        let warnings = std::mem::take(&mut found.warnings);
        let known_calls = std::mem::take(&mut found.known_calls);
        let written = found.written.take();
        self.known_calls.extend(known_calls);
        self.literals.extend(written);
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
    /// What calls of functions with a `require` are checked against.
    contracts: HashMap<DefId, contracts::Contract>,
    /// The standard library's functions with a `require`, which the
    /// interpreter checks (`std_contracts.rs`), and the calls it checks.
    std_contracts: HashMap<DefId, std_contracts::StdContract>,
    known_calls: Vec<KnownCheck>,
    /// The number type of each variable written out as its value in a
    /// known call, by its place: the interpreter reads a literal's type
    /// there, and `0.1` alone would be a `Float`.
    written: RefCell<Vec<(u32, Ty)>>,
    /// The records with an `invariant` (`makes.rs`).
    records: HashMap<DefId, makes::Record>,
    /// The `const`s a test that may leave the function asks about, known
    /// no more until its end (`walk.rs`).
    hidden: Vec<(DefId, Holds)>,
    /// The `const`s that name a rate rounded too early.
    rates: HashMap<DefId, lost_fractions::NamedRate>,
    errors: Vec<(Span, String)>,
    warnings: Vec<(Span, String)>,
}

/// A value the compiler knows.
#[derive(Clone)]
enum Holds {
    Whole(BigInt),
    /// A number literal with a point, exactly (`numbers.rs`).
    Exact(numbers::Exact),
    /// A list, by how many items it has (`lists.rs`).
    List(usize),
    /// A dict, by its keys (`dicts.rs`).
    Keys(Vec<String>),
    /// Text (`texts.rs`).
    Text(String),
    Nothing,
}

impl Holds {
    fn whole(&self) -> Option<&BigInt> {
        match self {
            Holds::Whole(n) => Some(n),
            _ => None,
        }
    }
}

mod builtin_requires;
mod contracts;
mod dicts;
pub(crate) mod help;
mod lets;
mod lists;
mod lost_fractions;
mod makes;
mod numbers;
mod powers;
mod reads;
mod rounds;
mod std_contracts;
mod texts;
mod walk;

use help::Written;
pub use makes::{KnownCheck, KnownMake};
pub(crate) use numbers::{compare as compare_exact, parse as exact};
pub use reads::{KnownArg, Part, parts_of};
pub use std_contracts::KnownCall;
pub use {contracts::results, help::widened};

impl Known<'_, '_> {
    /// The value of `e` when the compiler knows it: whole-number literals
    /// and known `const`s, joined by `+ - * / %` and a minus, and converted to
    /// a whole-number type they fit (`Int8(i)`).
    fn value(&self, e: &Expr) -> Option<BigInt> {
        match &e.kind {
            ExprKind::Int(n) => (!self.is_float(e)).then(|| BigInt::from(*n)),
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
                    // Only as whole numbers: `18 / 100` may be a fraction.
                    BinaryOp::Div | BinaryOp::Rem
                        if b.sign() == Sign::NoSign || self.whole(e).is_none() =>
                    {
                        return None;
                    }
                    BinaryOp::Div => a / b,
                    BinaryOp::Rem => a % b,
                    _ => return None,
                })
            }
            _ => None,
        }
    }

    /// What `e` holds when the compiler knows it: a whole number as
    /// `value` gives it, a list's length, a dict's keys, text, or `none`.
    fn holds(&self, e: &Expr) -> Option<Holds> {
        if self.is_none(e) {
            return Some(Holds::Nothing);
        }
        (self.value(e).map(Holds::Whole))
            .or_else(|| self.decimal_literal(e))
            .or_else(|| self.list_len(e).map(Holds::List))
            .or_else(|| self.dict_keys(e).map(Holds::Keys))
            .or_else(|| self.text(e).map(Holds::Text))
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
            ExprKind::Index { base, index } => self.missing_key(base, index),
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
}
