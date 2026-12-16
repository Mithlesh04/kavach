// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code that never runs (spec 4.7): a `match` arm that can't match, an
//! `else if` that can't be true, and a `while` loop that never ends. Each
//! is a warning that says what to change. The checks look only at what
//! the code says (names, numbers, patterns), so they never warn about
//! code that can run.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind, Resolution};
use std::collections::HashSet;

impl Checker<'_> {
    pub(crate) fn check_never_runs(&mut self, file: &File) {
        let mut inout = HashSet::new();
        for item in &file.items {
            inout_fns(item, &mut inout);
        }
        let whole = (self.locals.iter())
            .filter(|(_, t)| match self.inf.resolve(t) {
                Ty::Prim(p) => p.is_int(),
                _ => false,
            })
            .map(|(def, _)| *def)
            .collect();
        let mut found = NeverRuns {
            res: self.res,
            whole,
            inout,
            found: Vec::new(),
            seen: HashSet::new(),
        };
        walk_file(&mut found, &mut file.clone());
        for (span, code, message) in found.found {
            self.warn(span, code, &message);
        }
    }
}

/// The names of functions and methods with an `inout` parameter: a call
/// to one may change a variable passed to it.
fn inout_fns(item: &Item, out: &mut HashSet<String>) {
    match &item.kind {
        ItemKind::Fn(f) if f.params.iter().any(|p| p.is_inout) => {
            out.insert(f.name.name.clone());
        }
        ItemKind::Type(t) => {
            if let TypeBody::Record(r) = &t.body {
                r.methods.iter().for_each(|m| inout_fns(m, out));
            }
        }
        ItemKind::Extend(e) => e.methods.iter().for_each(|m| inout_fns(m, out)),
        _ => {}
    }
}

struct NeverRuns<'r> {
    res: &'r Resolution,
    /// The variables that hold a whole number: `n > 10` is `n >= 11`.
    whole: HashSet<DefId>,
    inout: HashSet<String>,
    /// Each warning: where, its code and what it says.
    found: Vec<(Span, Code, String)>,
    /// Conditions already reported, as a chain's later `if`s are visited
    /// again on their own.
    seen: HashSet<u32>,
}

impl VisitMut for NeverRuns<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Match { arms, .. } => self.arms(arms),
            ExprKind::If { .. } => self.chain(e),
            _ => {}
        }
        walk_expr(self, e);
    }

    fn stmt(&mut self, s: &mut Stmt) {
        match &s.kind {
            StmtKind::While { cond, body, .. } => self.endless(cond, body),
            StmtKind::For {
                pattern,
                iter,
                body,
                ..
            } => self.past_end(pattern, iter, body),
            _ => {}
        }
        walk_stmt(self, s);
    }
}

/// What an unguarded arm's pattern matches, to compare arms: everything,
/// every value of a variant, one value, a range's, its last value in, or
/// what a pattern with others inside it does.
#[derive(PartialEq)]
enum Covers {
    All,
    Variant(String),
    Value(String),
    Range(i128, i128),
    Shape(String),
}

/// The first and last whole numbers, or characters' code points, that
/// `p`, a literal or a range, matches.
fn span_of(p: &Pattern) -> Option<(i128, i128)> {
    fn at(e: &Expr) -> Option<i128> {
        Some(match &e.kind {
            ExprKind::Int(v) => i128::from(*v),
            ExprKind::Char(c) => i128::from(u32::from(*c)),
            ExprKind::Unary(UnaryOp::Neg, x) => -at(x)?,
            _ => return None,
        })
    }
    match &p.kind {
        PatternKind::Literal(e) => at(e).map(|n| (n, n)),
        PatternKind::Range { lo, hi, inclusive } => {
            let (lo, hi) = (at(lo)?, at(hi)?);
            Some((lo, if *inclusive { hi } else { hi - 1 }))
        }
        _ => None,
    }
}

fn covers(res: &Resolution, p: &Pattern) -> Option<Covers> {
    let catch_all = |p: &Pattern| matches!(p.kind, PatternKind::Wildcard | PatternKind::Binding(_));
    Some(match &p.kind {
        PatternKind::Wildcard | PatternKind::Binding(_) => Covers::All,
        PatternKind::Variant { fields, .. } => {
            let name = variant(res, p)?;
            let whole = fields
                .as_ref()
                .is_none_or(|fs| fs.iter().all(|f| catch_all(&f.pattern)));
            match whole {
                true => Covers::Variant(name),
                false => Covers::Shape(shape(res, p)?),
            }
        }
        PatternKind::Tuple(_) => Covers::Shape(shape(res, p)?),
        PatternKind::Literal(e) => Covers::Value(literal(e)?),
        PatternKind::None => Covers::Value("none".into()),
        PatternKind::Range { .. } => {
            let (lo, hi) = span_of(p)?;
            Covers::Range(lo, hi)
        }
        _ => return None,
    })
}

/// Pattern `p` as text that is the same for a pattern that matches the
/// same values: `_` for a name, and a variant's fields that test nothing
/// left out. A type check (`s: String`) has none.
fn shape(res: &Resolution, p: &Pattern) -> Option<String> {
    let catch_all = |p: &Pattern| matches!(p.kind, PatternKind::Wildcard | PatternKind::Binding(_));
    Some(match &p.kind {
        PatternKind::Wildcard | PatternKind::Binding(_) => "_".to_string(),
        PatternKind::None => "none".to_string(),
        PatternKind::Literal(e) => literal(e)?,
        PatternKind::Range { .. } => {
            let (lo, hi) = span_of(p)?;
            format!("{lo}..={hi}")
        }
        PatternKind::Tuple(items) => {
            let items: Option<Vec<String>> = items.iter().map(|i| shape(res, i)).collect();
            format!("({})", items?.join(", "))
        }
        PatternKind::Variant { fields, .. } => {
            let fields: Option<Vec<String>> = (fields.iter().flatten().enumerate())
                .filter(|(_, f)| !catch_all(&f.pattern))
                .map(|(k, f)| {
                    let name = f.name.as_ref().map_or(k.to_string(), |n| n.name.clone());
                    Some(format!("{name}: {}", shape(res, &f.pattern)?))
                })
                .collect();
            format!("{}({})", variant(res, p)?, fields?.join(", "))
        }
        _ => return None,
    })
}

/// A literal's value, as it is written.
fn literal(e: &Expr) -> Option<String> {
    Some(match &e.kind {
        ExprKind::Int(v) => v.to_string(),
        ExprKind::Float(digits) | ExprKind::BigInt(digits) => digits.clone(),
        // Text without `{…}` in it.
        ExprKind::Str(parts) => match &parts[..] {
            [] => "\"\"".to_string(),
            [StrPart::Text(s)] => format!("{s:?}"),
            _ => return None,
        },
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Char(c) => format!("{c:?}"),
        ExprKind::Unary(UnaryOp::Neg, x) => format!("-{}", literal(x)?),
        _ => return None,
    })
}

/// The variant a pattern names, if it is one: the definition it resolves
/// to, or else its path as written (`FsError.Denied` is not
/// `InboxError.Denied`).
fn variant(res: &Resolution, p: &Pattern) -> Option<String> {
    let PatternKind::Variant { path, .. } = &p.kind else {
        return None;
    };
    let last = path.segments.last()?;
    Some(match res.uses.get(&last.span.start) {
        Some(d) => format!("#{d}"),
        None => path
            .segments
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join("."),
    })
}

/// Whether `p` is a record pattern (spec 4.3): it names a type, not a
/// variant.
fn record(res: &Resolution, p: &Pattern) -> bool {
    let PatternKind::Variant { path, .. } = &p.kind else {
        return false;
    };
    (path.segments.last())
        .and_then(|last| res.uses.get(&last.span.start))
        .is_some_and(|d| res.defs[*d].kind == DefKind::Type)
}

impl NeverRuns<'_> {
    fn arms(&mut self, arms: &[MatchArm]) {
        let mut before: Vec<Covers> = Vec::new();
        for arm in arms {
            let hidden = before.iter().find_map(|b| match b {
                Covers::All => Some("the arm above it matches every value first".to_string()),
                Covers::Variant(v) if variant(self.res, &arm.pattern).as_ref() == Some(v) => {
                    let what = if record(self.res, &arm.pattern) {
                        "record type"
                    } else {
                        "variant"
                    };
                    Some(format!(
                        "an arm above it matches every value of that {what} first"
                    ))
                }
                b if covers(self.res, &arm.pattern).as_ref() == Some(b) => {
                    Some("an arm above it has the same pattern".to_string())
                }
                Covers::Range(lo, hi)
                    if span_of(&arm.pattern).is_some_and(|(a, b)| *lo <= a && b <= *hi) =>
                {
                    Some("a range in an arm above it holds every value it matches".to_string())
                }
                _ => None,
            });
            if let Some(why) = hidden {
                self.found.push((
                    arm.pattern.span,
                    Code::NeverRuns,
                    format!("this arm never matches: {why}. Remove it, or move it up (spec 4.7)"),
                ));
            }
            if arm.guard.is_none() {
                before.extend(covers(self.res, &arm.pattern));
            }
        }
    }
}

mod chains;
mod loops;
