// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways to fix one crash (spec 11.10), each with what `kavach fix
//! file:line --option N` writes for it, where Kavach can write it: a
//! `require` that speaks only of the parameters, an early `return` of a
//! default, or a default in place of a missing item.

use super::fix_code::{default_for, default_of};
use super::fix_spot::{Spot, spot};
use super::fixes;
use crate::interp::Interp;
use kavach_ast::{Arg, AssignOp, BinaryOp, Expr, ExprKind, FnDecl, Span};
use kavach_checker::Ty;

/// One way to fix a crash.
#[derive(Clone, Debug)]
pub struct Fix {
    /// What to do, and when to choose it.
    pub text: String,
    /// New text for a part of the program's source, when Kavach can write
    /// this fix.
    pub edit: Option<(Span, String)>,
}

impl Fix {
    fn by_hand(text: String) -> Fix {
        Fix { text, edit: None }
    }
}

/// The fixes as a report lists them, and the line that says how to have
/// one written: `at` is `stats.kav:14`.
pub fn fix_lines(fixes: &[Fix], at: &str) -> String {
    let mut text = String::from("  How to fix (pick one):\n");
    for (n, fix) in fixes.iter().enumerate() {
        text.push_str(&format!("    {}. {}\n", n + 1, fix.text));
    }
    let can: Vec<String> = (fixes.iter().enumerate())
        .filter(|(_, f)| f.edit.is_some())
        .map(|(n, _)| (n + 1).to_string())
        .collect();
    let Some(first) = can.first() else {
        return text;
    };
    let which = match can.len() {
        n if n == fixes.len() => String::new(),
        1 => "   (the others are yours to write)".to_string(),
        _ => format!("   ({}; the others are yours to write)", can.join(" or ")),
    };
    text + &format!("  Apply one: kavach fix {at} --option {first}{which}\n")
}

impl<'a> Interp<'a> {
    /// The ways to fix the panic with `message` at `at`, code of the
    /// program's own.
    pub(super) fn fixes(&self, message: &str, at: Span) -> Vec<Fix> {
        let f = self.function_at(at);
        let ret = f.and_then(|f| f.ret.as_ref());
        let ret = ret.map_or("()", |r| self.text(r.span));
        let code = self.text(at).lines().next().unwrap_or("").trim();
        let plain = || (fixes::suggest(message, code, ret).into_iter()).map(Fix::by_hand);
        let Some((f, spot)) = f.and_then(|f| Some((f, spot(f, at)?))) else {
            return plain().collect();
        };
        let found = if message.starts_with("division by zero") {
            self.division(f, &spot, ret)
        } else if message.starts_with("index") {
            self.missing_item(f, &spot, ret)
        } else if message.contains("`.unwrap()` on `none`") {
            self.unwrapped(&spot, ret)
        } else if message.starts_with("contract failed: require") {
            self.broken_require(f, &spot, ret)
        } else {
            None
        };
        found.unwrap_or_else(|| plain().collect())
    }

    /// The program's own function whose body holds `at`: the innermost.
    fn function_at(&self, at: Span) -> Option<&'a FnDecl> {
        let methods = self.methods.values().flat_map(|m| m.values());
        let extended = self.ext_methods.values().flat_map(|m| m.values());
        (self.fns.values().chain(methods).chain(extended))
            .filter_map(|f| Some((*f, f.body.as_ref()?.span)))
            .filter(|(_, body)| body.start <= at.start && at.end <= body.end)
            .min_by_key(|(_, body)| body.end - body.start)
            .map(|(f, _)| f)
    }

    fn division(&self, f: &FnDecl, spot: &Spot, ret: &str) -> Option<Vec<Fix>> {
        let by = match (&spot.expr, &spot.assign) {
            (Some(e), _) => match &e.kind {
                ExprKind::Binary(BinaryOp::Div | BinaryOp::Rem, _, by) => by,
                _ => return None,
            },
            (_, Some((_, AssignOp::Div | AssignOp::Rem, value))) => value,
            _ => return None,
        };
        let (is_zero, not_zero) = match &by.kind {
            ExprKind::Call { callee, args, .. } if args.is_empty() => match &callee.kind {
                ExprKind::Field { base, name, .. } if name.name == "len" => {
                    let base = self.text(base.span);
                    (
                        format!("{base}.is_empty()"),
                        format!("not {base}.is_empty()"),
                    )
                }
                _ => return None,
            },
            _ => {
                let by = self.whole(by);
                (format!("{by} == 0"), format!("{by} != 0"))
            }
        };
        Some(vec![
            Fix::by_hand(fixes::error(ret)),
            self.require(f, &not_zero, &[by]),
            self.default(f, spot, &is_zero, &[by], ret),
        ])
    }

    fn missing_item(&self, f: &FnDecl, spot: &Spot, ret: &str) -> Option<Vec<Fix>> {
        let place = match (&spot.expr, &spot.assign) {
            (Some(e), _) => e,
            (_, Some((target, ..))) => target,
            _ => return None,
        };
        let ExprKind::Index { base, index } = &place.kind else {
            return None;
        };
        let Some(Ty::List(item)) = self.type_at(&base.type_key()) else {
            return None;
        };
        let (list, i) = (self.text(base.span), self.text(index.span));
        let there = match &index.kind {
            ExprKind::Int(0) => format!("not {list}.is_empty()"),
            ExprKind::Int(n) => format!("{list}.len() > {n}"),
            ExprKind::Part { .. } | ExprKind::Tuple(_) | ExprKind::Dims(_) => return None,
            _ if i.starts_with('#') => return None,
            _ => format!("0 <= {} < {list}.len()", self.whole(index)),
        };
        let first = match &spot.expr {
            Some(e) => {
                let default = default_of(item);
                let shown = default.unwrap_or("…");
                Fix {
                    text: format!(
                        "Use `{list}.get({i}) ?? {shown}`.\n       Choose this if a missing item has a sensible default."
                    ),
                    edit: default.map(|d| {
                        (
                            e.span,
                            self.fitted(e.span, &format!("{list}.get({i}) ?? {d}")),
                        )
                    }),
                }
            }
            None => Fix::by_hand(format!(
                "Set it only when it is there: if {there} {{ … }}\n       Choose this if a missing item is no mistake."
            )),
        };
        Some(vec![
            first,
            self.require(f, &there, &[base, index]),
            Fix::by_hand(fixes::error(ret)),
        ])
    }

    fn unwrapped(&self, spot: &Spot, ret: &str) -> Option<Vec<Fix>> {
        let e = spot.expr.as_ref()?;
        let ExprKind::Call { callee, .. } = &e.kind else {
            return None;
        };
        let ExprKind::Field { base, .. } = &callee.kind else {
            return None;
        };
        let Some(Ty::Optional(inner)) = self.type_at(&base.type_key()) else {
            return None;
        };
        let default = default_of(inner);
        let value = self.whole(base);
        Some(vec![
            Fix {
                text: format!(
                    "Use a default: `{value} ?? {}`, or handle `none` with `if let` or `match`.\n       Choose this if a missing value has a sensible default.",
                    default.unwrap_or("…")
                ),
                edit: default.map(|d| (e.span, self.fitted(e.span, &format!("{value} ?? {d}")))),
            },
            Fix::by_hand(fixes::error(ret)),
        ])
    }

    /// A `require` of the function called at the spot, with the call's
    /// arguments in place of its parameters.
    fn broken_require(&self, f: &FnDecl, spot: &Spot, ret: &str) -> Option<Vec<Fix>> {
        let ExprKind::Call { callee, args, .. } = &spot.expr.as_ref()?.kind else {
            return None;
        };
        let (name, receiver) = match &callee.kind {
            ExprKind::Name(n) => (n, None),
            ExprKind::Field { base, name, .. } => (name, Some(&**base)),
            _ => return None,
        };
        let def = (self.c.method_calls.get(&name.span.start))
            .or_else(|| self.c.resolution.uses.get(&name.span.start))?;
        let declared = self.c.resolution.defs[*def].span?;
        let methods = self.methods.values().flat_map(|m| m.values());
        let extended = self.ext_methods.values().flat_map(|m| m.values());
        let called =
            (self.fns.values().chain(methods).chain(extended)).find(|f| f.name.span == declared)?;
        let given = given(called, receiver, args)?;
        let conditions: Option<Vec<String>> = (called.requires.iter())
            .map(|r| self.with_arguments(r, &given))
            .collect();
        let condition = conditions?.join(" and ");
        let used: Vec<&Expr> = given.iter().map(|(_, e)| *e).collect();
        let mut copy = self.require(f, &condition, &used);
        copy.text = format!("Copy that contract onto this function: require {condition}");
        let guard = self.default(f, spot, &format!("not ({condition})"), &used, ret);
        Some(vec![copy, guard, Fix::by_hand(fixes::error(ret))])
    }

    /// The condition `e` of a called function, with what is `given` for
    /// its parameters written in their places.
    fn with_arguments(&self, e: &Expr, given: &[(&str, &Expr)]) -> Option<String> {
        let mut names = super::fix_spot::names(e);
        names.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
        let mut text = self.text(e.span).to_string();
        for (at, name) in names {
            let Some((_, value)) = given.iter().find(|(p, _)| *p == name) else {
                // Another name of the callee's module may mean nothing here.
                return None;
            };
            let (from, to) = (at.start - e.span.start, at.end - e.span.start);
            text.replace_range(from as usize..to as usize, &self.whole(value));
        }
        Some(text)
    }

    /// "Forbid it": `require condition` on `f`, written when `parts`, what
    /// the condition is made of, are known where `f` starts.
    fn require(&self, f: &FnDecl, condition: &str, parts: &[&Expr]) -> Fix {
        let known = parts
            .iter()
            .all(|e| self.known_before(e, f.name.span.start, f));
        Fix {
            text: match known {
                true => fixes::require(condition),
                false => fixes::require_that(condition),
            },
            edit: known.then(|| self.contract_line(f, condition)).flatten(),
        }
    }

    /// "Use a default": `if bad { return … }` before the statement that
    /// panicked.
    fn default(&self, f: &FnDecl, spot: &Spot, bad: &str, parts: &[&Expr], ret: &str) -> Fix {
        // A `return` in a lambda gives the lambda's value.
        let default = default_for(ret).filter(|_| !spot.in_lambda);
        let returns = match default {
            Some("") => "return".to_string(),
            Some(d) => format!("return {d}"),
            None => "return …".to_string(),
        };
        let choose = match default {
            Some(d) if !d.is_empty() => format!("{d} is a correct answer"),
            Some(_) => "there is nothing to do then".to_string(),
            None => "a default is a correct answer".to_string(),
        };
        let known = parts
            .iter()
            .all(|e| self.known_before(e, spot.stmt.start, f));
        let edit = (known && default.is_some())
            .then(|| self.guard_line(f, spot, bad, &returns))
            .flatten();
        Fix {
            text: format!(
                "Use a default. Add: if {bad} {{ {returns} }}\n       Choose this if {choose}."
            ),
            edit,
        }
    }
}

/// Each parameter of `called` with the argument for it; `None` when one
/// is left to its default.
fn given<'x>(
    called: &'x FnDecl,
    receiver: Option<&'x Expr>,
    args: &'x [Arg],
) -> Option<Vec<(&'x str, &'x Expr)>> {
    let mut out = Vec::new();
    let mut plain = args.iter().filter(|a| a.name.is_none());
    for p in &called.params {
        let name = p.name.name.as_str();
        if p.ty.is_none() {
            out.push(("self", receiver?));
            continue;
        }
        let named = args
            .iter()
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == name));
        out.push((name, &named.or_else(|| plain.next())?.value));
    }
    Some(out)
}
