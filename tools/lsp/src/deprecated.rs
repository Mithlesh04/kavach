// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fix for a call to a deprecated function (spec 12.6): the call
//! becomes the function's `fix` expression, its parameters replaced by
//! the call's arguments. The new code must mean what the call did, so a
//! rewrite is left out when it would lose a comment, run an argument more
//! or less than once, reach another name, or work in another number type:
//! the 1 of `half(1)`, whose parameter is a `Decimal`, is an `Int` in
//! `1 / 2`, so it is written `Decimal(1) / 2`.

use crate::fixes::Edit;
use crate::kept::{after, comments, moved, number_types, numbers};
use crate::run_once::{Use, once};
use kavach_ast::visit::{VisitMut, walk_expr, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_checker::Ty;
use kavach_driver::Compiled;
use kavach_resolver::DefKind;
use std::collections::HashSet;

/// What a name in a `fix` becomes: a parameter's argument, with the
/// parameter's type, or a name of the function's own module, as it is
/// written at the call.
enum Becomes<'a> {
    Argument(&'a Expr, Option<&'a Ty>),
    Own(usize, String),
}

/// A piece of the rewritten call: what a name of the `fix` becomes, and
/// where it is in the new text; with the argument alone, without what
/// is written around it.
struct Piece<'a> {
    becomes: &'a Becomes<'a>,
    at: (usize, usize),
    inner: usize,
}

/// The fix for the call whose callee starts at byte `at` of the file at
/// `path`, whose text `text` starts at byte `base` of the source.
pub(crate) fn rewrite(
    c: &Compiled,
    path: &str,
    (base, text): (usize, &str),
    at: usize,
) -> Option<Edit> {
    let mut find = FindCall {
        at: (base + at) as u32,
        alone: HashSet::new(),
        call: None,
    };
    walk_file(&mut find, &mut c.file.clone());
    let (callee, name, args, span) = find.call?;
    let res = &c.resolution;
    let def = *res.uses.get(&name.start)?;
    let declared = res.defs[def].span?;
    let f = c.file.items.iter().find_map(|i| match &i.kind {
        ItemKind::Fn(f) if f.name.span == declared => Some(f),
        _ => None,
    })?;
    let fix = f.deprecated.as_ref()?.fix.as_ref()?;
    // Each parameter's argument, or else its default.
    let params: Vec<&Param> = f.params.iter().filter(|p| p.name.name != "self").collect();
    let mut positional = args.iter().filter(|a| a.name.is_none());
    let mut values = Vec::new();
    for p in &params {
        let named = (args.iter()).find(|a| a.name.as_ref().is_some_and(|n| n.name == p.name.name));
        let given = named.or_else(|| positional.next()).map(|a| &a.value);
        values.push(given.or(p.default.as_ref())?);
    }
    // `billing.refund(o)`: names of the function's module get `billing.`.
    let called = callee.text(&c.src);
    let module = called.rfind('.').map_or("", |i| &called[..=i]);
    let mut found = Names {
        found: Vec::new(),
        alone: HashSet::from([(fix.span.start, fix.span.end)]),
        many: 0,
    };
    found.expr(&mut fix.clone());
    found.found.sort_by_key(|(id, _)| id.span.start);
    let (mut names, mut uses) = (Vec::new(), Vec::new());
    for (id, many) in &found.found {
        let Some(&d) = res.uses.get(&id.span.start) else {
            continue;
        };
        let def = &res.defs[d];
        let becomes = match params.iter().position(|p| Some(p.name.span) == def.span) {
            Some(i) => {
                uses.push(Use {
                    param: i,
                    many: *many,
                });
                Becomes::Argument(values[i], c.local_types.get(&d))
            }
            None => {
                let own = matches!(def.kind, DefKind::Fn | DefKind::Type);
                let module = if own { module } else { "" };
                Becomes::Own(d, format!("{module}{}", id.name))
            }
        };
        names.push((id, becomes));
    }
    if !once(&args, &values, &uses) {
        return None;
    }
    let alone = find.alone.contains(&(span.start, span.end));
    let from = (span.start as usize).checked_sub(base)?;
    let to = (span.end as usize).checked_sub(base)?;
    // Each name as it is written, but the `typed` ones, in their place in
    // the `fix`: an argument in its parameter's own type.
    let written = |typed: &HashSet<usize>| {
        let (mut new, mut pieces) = (String::new(), Vec::new());
        let mut done = fix.span.start;
        for (i, (id, becomes)) in names.iter().enumerate() {
            new.push_str(&c.src[done as usize..id.span.start as usize]);
            done = id.span.end;
            let start = new.len();
            let own = (id.span.start, id.span.end);
            let inner = match becomes {
                Becomes::Own(_, name) => {
                    new.push_str(name);
                    start
                }
                Becomes::Argument(value, want) => {
                    let want = match want {
                        Some(Ty::Prim(p)) if typed.contains(&i) && p.is_numeric() => Some(p.name()),
                        _ => None,
                    };
                    let text = value.span.text(&c.src);
                    let (text, before) = match want {
                        Some(ty) => (format!("{ty}({text})"), ty.len() + 1),
                        None if found.alone.contains(&own) => (text.to_string(), 0),
                        None => {
                            let grouped = grouped(value, text);
                            let more = usize::from(grouped.len() > text.len());
                            (grouped, more)
                        }
                    };
                    new.push_str(&text);
                    start + before
                }
            };
            pieces.push(Piece {
                becomes,
                at: (start, new.len()),
                inner,
            });
        }
        new.push_str(&c.src[done as usize..fix.span.end as usize]);
        // `10 - before(5)`: what an operator takes goes in brackets.
        if !alone && grouped(fix, &new).len() > new.len() {
            new = format!("({new})");
            for p in &mut pieces {
                p.at = (p.at.0 + 1, p.at.1 + 1);
                p.inner += 1;
            }
        }
        let e = Edit {
            title: format!("Replace with `{new}`"),
            from,
            to,
            text: new,
            safe: true,
        };
        (e, pieces)
    };
    let mut typed = HashSet::new();
    for _ in 0..2 {
        let (e, pieces) = written(&typed);
        if !comments(text, &e) {
            return None;
        }
        let now = after(path, text, &e);
        let other = |p: &Piece| !means_the_same(c, &now, (base, &e), p);
        let others: HashSet<usize> = (pieces.iter().enumerate())
            .filter(|(_, p)| other(p))
            .map(|(i, _)| i)
            .collect();
        if others.is_empty() {
            let same =
                numbers(c, base, &e, &now) && same_type(c, &now, span, (base + from, e.text.len()));
            return same.then_some(e);
        }
        typed = others;
    }
    None
}

/// Whether what `span` gave and what the `len` bytes at `at` give now are
/// of the same number type, where both are known.
fn same_type(c: &Compiled, now: &Compiled, span: Span, (at, len): (usize, usize)) -> bool {
    let was = c.expr_types.get(&(span.start, span.end));
    let is = now.expr_types.get(&(at as u32, (at + len) as u32));
    match (was, is) {
        (Some(was), Some(is)) if *is != Ty::Error => number_types(was) == number_types(is),
        _ => true,
    }
}

/// Whether a piece of the rewritten call is what it was in the function:
/// a name of its own module, or an argument of the parameter's type, each
/// number in it of the type it had at the call.
fn means_the_same(c: &Compiled, now: &Compiled, (base, e): (usize, &Edit), p: &Piece) -> bool {
    let start = base + e.from;
    let (value, want) = match p.becomes {
        Becomes::Own(def, name) => {
            // Its last name, after the module's.
            let last = name.rfind('.').map_or(0, |i| i + 1);
            let at = (start + p.at.0 + last) as u32;
            let Some(&d) = now.resolution.uses.get(&at) else {
                return true;
            };
            let was = c.resolution.defs[*def]
                .span
                .map(|s| moved(base, e, s.start));
            let is = now.resolution.defs[d].span.map(|s| Some(s.start));
            return was == is;
        }
        Becomes::Argument(value, want) => (value, want),
    };
    let typed = p.inner > p.at.0 && !now_grouped(e, p);
    let at = (start + p.at.0) as u32;
    let is = now.expr_types.get(&(at, (start + p.at.1) as u32));
    let given = c.expr_types.get(&(value.span.start, value.span.end));
    let want = match want {
        Some(Ty::Param(_)) | None => given,
        want => *want,
    };
    if let (Some(want), Some(is)) = (want, is)
        && *is != Ty::Error
        && number_types(want) != number_types(is)
    {
        return false;
    }
    // `Decimal(1)`: a number alone is as exact there as it is here.
    if typed && alone_number(value) {
        return true;
    }
    (c.literal_types.iter())
        .filter(|(at, _)| (value.span.start..value.span.end).contains(at))
        .all(|(at, was)| {
            let at = start + p.inner + (at - value.span.start) as usize;
            let is = now.literal_types.get(&(at as u32));
            is.is_none_or(|is| is == was)
        })
}

/// Whether the argument is in brackets only, not in `Decimal(…)`.
fn now_grouped(e: &Edit, p: &Piece) -> bool {
    e.text[p.at.0..].starts_with('(') && p.inner == p.at.0 + 1
}

/// Whether `e` is a number written alone, with its minus.
fn alone_number(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_) => true,
        ExprKind::Unary(UnaryOp::Neg, x) => alone_number(x),
        _ => false,
    }
}

/// `text` of `e`, in parentheses unless it is one piece already.
pub(crate) fn grouped(e: &Expr, text: &str) -> String {
    match e.kind {
        _ if e.is_open_pipe() => format!("({text})"),
        ExprKind::Name(_)
        | ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Str(_)
        | ExprKind::Bool(_)
        | ExprKind::Infinity
        | ExprKind::Call { .. }
        | ExprKind::Field { .. }
        | ExprKind::Index { .. }
        | ExprKind::List(_)
        | ExprKind::Tuple(_) => text.to_string(),
        _ if bracketed(text) => text.to_string(),
        _ => format!("({text})"),
    }
}

/// Whether the first bracket of `text` closes at its end: `(a + b)`, not
/// `(a) + (b)`.
fn bracketed(text: &str) -> bool {
    let mut depth = 0;
    text.starts_with('(')
        && text.char_indices().all(|(i, ch)| {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            depth > 0 || i + 1 == text.len()
        })
}

/// The call whose callee starts at `at`: the callee's span (from the
/// module, in `billing.refund`), its name's, the arguments and the
/// call's span. And every expression that stands alone in the file.
struct FindCall {
    at: u32,
    alone: HashSet<(u32, u32)>,
    call: Option<(Span, Span, Vec<Arg>, Span)>,
}

impl VisitMut for FindCall {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call { callee, args, .. } = &e.kind
            && let (true, ExprKind::Name(id)) = (callee.span.start == self.at, &callee.kind)
            // `x |> f()`: its text isn't `f(x)`'s (spec 1.8).
            && !e.is_piped()
        {
            self.call = Some((callee.span, id.span, args.clone(), e.span));
        }
        let mut alone = |x: &Expr| self.alone.insert((x.span.start, x.span.end));
        match &e.kind {
            ExprKind::Call { args, .. } => {
                args.iter().for_each(|a| _ = alone(&a.value));
            }
            ExprKind::List(xs) | ExprKind::Tuple(xs) => xs.iter().for_each(|x| _ = alone(x)),
            ExprKind::If { cond: x, .. } | ExprKind::Return(Some(x)) => _ = alone(x),
            ExprKind::Match { scrutinee, arms } => {
                alone(scrutinee);
                arms.iter().for_each(|a| _ = alone(&a.body));
            }
            ExprKind::Lambda { body, .. } => _ = alone(body),
            ExprKind::Str(parts) => {
                for p in parts {
                    if let StrPart::Expr(x) = p {
                        alone(x);
                    }
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }

    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Let { value: x, .. }
        | StmtKind::Assign { value: x, .. }
        | StmtKind::For { iter: x, .. }
        | StmtKind::While { cond: x, .. }
        | StmtKind::Expr(x) = &s.kind
        {
            self.alone.insert((x.span.start, x.span.end));
        }
        walk_stmt(self, s);
    }
}

/// Every name an expression reads, and where an expression stands
/// alone: the whole of it, or a call's argument. An argument put there
/// needs no parentheses.
struct Names {
    /// With whether it may be read another number of times than once: in a
    /// lambda, or on one side of a choice.
    found: Vec<(Ident, bool)>,
    alone: HashSet<(u32, u32)>,
    many: usize,
}

impl VisitMut for Names {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Name(id) => self.found.push((id.clone(), self.many > 0)),
            ExprKind::Call { args, .. } => {
                (self.alone).extend(args.iter().map(|a| (a.value.span.start, a.value.span.end)));
            }
            _ => {}
        }
        let many = usize::from(crate::run_once::chooses(e));
        self.many += many;
        walk_expr(self, e);
        self.many -= many;
    }
}

#[cfg(test)]
mod tests {
    const HALF: &str = "deprecated \"use half_of instead\" fix half_of(n * 2, by: by)\nfn half(n: Int, by: Int = 4) -> Int {\n    n / by\n}\n\nfn half_of(n: Int, by: Int) -> Int {\n    n / by\n}\n\n";

    /// What the call on the line `call` becomes.
    fn rewritten(call: &str) -> String {
        let src = format!("{HALF}fn main() {{\n    print({call})\n}}\n");
        let c = kavach_driver::compile(&src, "fix.kav", Default::default());
        let at = src.rfind(call).unwrap();
        let e = crate::fixes::fix(
            &c,
            "fix.kav",
            &src,
            "`half` is deprecated: use half_of instead",
            at,
        )
        .unwrap();
        e.text
    }

    #[test]
    fn calls_become_the_fix_with_their_arguments() {
        let cases = [
            ("half(10)", "half_of(10 * 2, by: 4)"),
            ("half(10, 3)", "half_of(10 * 2, by: 3)"),
            ("half(by: 5, n: 1)", "half_of(1 * 2, by: 5)"),
            ("half(3 + 4, by: 1 + 1)", "half_of((3 + 4) * 2, by: 1 + 1)"),
            ("half(f(2))", "half_of(f(2) * 2, by: 4)"),
        ];
        for (call, want) in cases {
            assert_eq!(rewritten(call), want, "{call}");
        }
    }

    /// Through its module, the fix's own names keep the module; through
    /// an import, `half_of` isn't in scope, so the call is left.
    #[test]
    fn a_project_call_keeps_its_module_or_is_left() {
        let root = std::env::temp_dir().join(format!("kavach-deprecated-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("kavach.toml"), "[package]\nname = \"depp\"\n").unwrap();
        std::fs::write(
            root.join("src").join("billing.kav"),
            "deprecated \"use half_of instead\" fix half_of(n)\npub fn half(n: Int) -> Int {\n    n / 2\n}\n\npub fn half_of(n: Int) -> Int {\n    n / 2\n}\n",
        )
        .unwrap();
        let main = root.join("src").join("main.kav");
        let src = "use billing\nuse billing.{half}\n\nfn main() {\n    print(billing.half(4))\n    print(half(6))\n}\n";
        std::fs::write(&main, src).unwrap();
        let done = crate::fix_file(&main.to_string_lossy()).unwrap().0;
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(done, ["Replace with `billing.half_of(4)`"]);
        assert_eq!(text, src.replace("billing.half(4)", "billing.half_of(4)"));
    }
}
