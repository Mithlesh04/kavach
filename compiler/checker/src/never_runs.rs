// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code that never runs (spec 4.7): a `match` arm that can't match, an
//! `else if` that can't be true, and a `while` loop that never ends. Each
//! is a warning that says what to change. The checks look only at what
//! the code says (names, numbers, patterns), so they never warn about
//! code that can run.

use crate::checker::Checker;
use crate::number_mismatch::Kind;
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
        let mut found = NeverRuns {
            res: self.res,
            inout,
            found: Vec::new(),
            seen: HashSet::new(),
            wholes: (self.locals.iter())
                .filter(|(_, t)| whole(&self.defaulted(t)))
                .map(|(d, _)| *d)
                .collect(),
            whole_values: (self.expr_types.iter())
                .filter(|(_, t)| whole(&self.defaulted(t)))
                .map(|(s, _)| (s.start, s.end))
                .collect(),
        };
        walk_file(&mut found, &mut file.clone());
        for (span, code, message) in found.found {
            self.warn(span, code, &message);
        }
    }
}

/// Whether nothing lies between two neighbours of type `t`, as of whole
/// numbers and characters: a `T` in generic code may be a `Decimal`.
fn whole(t: &Ty) -> bool {
    match t {
        Ty::Prim(p) => crate::number_mismatch::kind(*p) == Kind::Whole,
        Ty::Optional(t) => whole(t),
        _ => false,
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
    inout: HashSet<String>,
    /// Each warning: where, its code and what it says.
    found: Vec<(Span, Code, String)>,
    /// Conditions already reported, as a chain's later `if`s are visited
    /// again on their own.
    seen: HashSet<u32>,
    /// The variables that hold whole numbers: `x < 6` means `x <= 5` only
    /// for one of these.
    wholes: HashSet<DefId>,
    /// The expressions that give whole numbers or characters, by span.
    whole_values: HashSet<(u32, u32)>,
}

impl VisitMut for NeverRuns<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Match { scrutinee, arms } => {
                let at = (scrutinee.span.start, scrutinee.span.end);
                self.arms(arms, self.whole_values.contains(&at));
            }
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
/// every value of a variant, one value, a range's, with whether its last
/// value is in, or what a pattern with others inside it does.
#[derive(PartialEq)]
enum Covers {
    All,
    Variant(String),
    Value(String),
    Range(i128, i128, bool),
    Shape(String),
}

/// The first and last whole numbers, or characters' code points, of `p`, a
/// literal or a range, and whether it matches the last. In `whole`
/// numbers `9..10` is the 9 alone; in others it is all from 9 up to 10.
fn span_of(p: &Pattern, whole: bool) -> Option<(i128, i128, bool)> {
    fn at(e: &Expr) -> Option<i128> {
        Some(match &e.kind {
            ExprKind::Int(v) => i128::from(*v),
            ExprKind::Char(c) => i128::from(u32::from(*c)),
            ExprKind::Unary(UnaryOp::Neg, x) => -at(x)?,
            _ => return None,
        })
    }
    match &p.kind {
        PatternKind::Literal(e) => at(e).map(|n| (n, n, true)),
        PatternKind::Range { lo, hi, inclusive } => {
            let (lo, hi) = (at(lo)?, at(hi)?);
            Some(match whole && !inclusive {
                true => (lo, hi - 1, true),
                false => (lo, hi, *inclusive),
            })
        }
        _ => None,
    }
}

fn covers(res: &Resolution, p: &Pattern, whole: bool) -> Option<Covers> {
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
            let (lo, hi, last) = span_of(p, whole)?;
            Covers::Range(lo, hi, last)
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
            // What lies between two neighbours isn't known here.
            let (lo, hi, last) = span_of(p, false)?;
            format!("{lo}..{}{hi}", if last { "=" } else { "" })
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
    /// The arms of a `match` on a value that is `whole`.
    fn arms(&mut self, arms: &[MatchArm], whole: bool) {
        let mut before: Vec<Covers> = Vec::new();
        for arm in arms {
            let all = arm.pattern.alternatives();
            // `1 | 1 => …`: one of several patterns, not the arm.
            let (this, above, same) = match all {
                [_] => (
                    "arm",
                    "an arm above it",
                    "an arm above it has the same pattern",
                ),
                _ => (
                    "pattern",
                    "a pattern before it",
                    "a pattern before it is the same",
                ),
            };
            for p in all {
                // `1 | _` is an error of its own.
                if all.len() > 1
                    && matches!(p.kind, PatternKind::Wildcard | PatternKind::Binding(_))
                {
                    break;
                }
                let hidden = before.iter().find_map(|b| match b {
                    Covers::All => Some("the arm above it matches every value first".to_string()),
                    Covers::Variant(v) if variant(self.res, p).as_ref() == Some(v) => {
                        let what = match record(self.res, p) {
                            true => "record type",
                            false => "variant",
                        };
                        Some(format!("{above} matches every value of that {what} first"))
                    }
                    b if covers(self.res, p, whole).as_ref() == Some(b) => Some(same.to_string()),
                    Covers::Range(lo, hi, last)
                        if span_of(p, whole).is_some_and(|(a, b, end)| {
                            *lo <= a && (b < *hi || b == *hi && (*last || !end))
                        }) =>
                    {
                        Some(format!("a range in {above} holds every value it matches"))
                    }
                    _ => None,
                });
                if let Some(why) = hidden {
                    let message = format!(
                        "this {this} never matches: {why}. Remove it, or move it up (spec 4.7)"
                    );
                    self.found.push((p.span, Code::NeverRuns, message));
                }
                if arm.guard.is_none() {
                    before.extend(covers(self.res, p, whole));
                }
            }
        }
    }
}

mod chains;
mod loops;
