// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A parameter added to a function or taken from it, together with its
//! argument in every call (spec 13.5).

use super::arguments::List;
use super::programs::{Program, programs_with};
use super::{
    Changed, Edit, Edits, Refused, checked, find, here, list_of, place, related, save, shown,
};
use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{AgentMember, Arg, Expr, ExprKind, FnDecl, Item, ItemKind, Param, Span, TypeBody};
use kavach_driver::Compiled;
use std::collections::BTreeSet;

/// `kavach edit add-param <function> "<parameter>" [value]`: the parameter
/// after the others, and `value` for it in every call.
pub fn add_param(
    file: Option<&str>,
    name: &str,
    param: &str,
    value: Option<&str>,
    write: bool,
) -> Result<Changed, Refused> {
    let (param, value) = (param.trim(), value.map(str::trim));
    let word = param.split(':').next().unwrap_or("");
    let word = word.split_whitespace().last().unwrap_or("").to_string();
    if !param.contains(':') || word.is_empty() {
        return Err(Refused::Asked(format!(
            "`{param}` isn't a parameter: write its name and type, as in \"rate: Int\""
        )));
    }
    let old = name.rsplit('.').next().unwrap_or(name);
    let programs = programs_with(file, &[old])?;
    let mut edits = Edits::new();
    let mut missing = 0;
    let all = functions(&programs, name)?;
    for (p, found) in programs.iter().zip(&all) {
        let c = &p.compiled;
        for f in &found.declared {
            let list = List::after(c, f.name.span.start, f.end, f.params.iter().map(param_span));
            put(c, list.and_then(|l| l.added(c, param)), &mut edits);
        }
        for call in &found.calls {
            match value {
                Some(value) => {
                    let list = call.list(c);
                    let arg = format!("{word}: {value}");
                    put(c, list.and_then(|l| l.added(c, &arg)), &mut edits);
                }
                None => missing += 1,
            }
        }
    }
    if missing > 0 && !param.contains('=') {
        let (calls, need) = match missing {
            1 => ("1 call".to_string(), "needs"),
            n => (format!("{n} calls"), "need"),
        };
        return Err(Refused::Asked(format!(
            "{calls} of `{name}` {need} a value for `{word}`: write it last, as in `kavach edit add-param {name} \"{param}\" 0`, or give the parameter a default, `{param} = 0`"
        )));
    }
    let after = checked(&programs, &mut edits)?;
    for (p, now) in programs.iter().zip(&after) {
        let Some(now) = now else { continue };
        if !crate::kept::same_everywhere(&p.compiled, &in_all(&p.compiled, &edits), now) {
            return Err(Refused::Asked(format!(
                "`{word}` is already the name of something else there: pick another name"
            )));
        }
    }
    save(&programs, edits, write)
}

/// `kavach delete <function>.<parameter>`: the parameter goes, and its
/// argument in every call.
pub fn remove_param(file: Option<&str>, name: &str, write: bool) -> Result<Changed, Refused> {
    let old = name.rsplit('.').nth(1).unwrap_or(name);
    let programs = programs_with(file, &[old])?;
    let (home, param) = find(&programs, name)?;
    let (function, word) = param.full.rsplit_once('.').unwrap_or(("", &param.full));
    let mut edits = Edits::new();
    let mut lost = BTreeSet::new();
    for (i, (p, found)) in (programs.iter().zip(functions(&programs, function)?)).enumerate() {
        let c = &p.compiled;
        // Where it is among the parameters, `self` not counted.
        let mut index = None;
        for f in &found.declared {
            let Some(at) = f.params.iter().position(|p| p.name.name == word) else {
                continue;
            };
            used(c, f, &f.params[at], i == home)?;
            index = Some(at - usize::from(f.params[0].name.name == "self"));
            let list = List::after(c, f.name.span.start, f.end, f.params.iter().map(param_span));
            put(c, list.and_then(|l| l.without(c, at)), &mut edits);
        }
        for call in &found.calls {
            let named = |a: &Arg| a.name.as_ref().is_some_and(|n| n.name == word);
            let by_place = || {
                let at = index.filter(|i| *i < call.args.len())?;
                let before = call.args.iter().take(at + 1);
                before.clone().all(|a| a.name.is_none()).then_some(at)
            };
            // None: the parameter has a default, which the call takes.
            let Some(at) = call.args.iter().position(named).or_else(by_place) else {
                continue;
            };
            let value = &call.args[at].value;
            if value.span.start < call.after {
                let (path, line) = line_of(c, value.span.start);
                return Err(Refused::Asked(format!(
                    "{path}:{line} gives `{word}` with `|>`: write that call as `{}(…)` first",
                    function.rsplit('.').next().unwrap_or(function)
                )));
            }
            if calls_something(value) {
                let (path, line) = line_of(c, value.span.start);
                lost.insert(format!(
                    "{path}:{line} no longer runs `{}`",
                    value.span.text(&c.src)
                ));
            }
            // A value before the `|>` is no part of the brackets' list.
            let outside = call.args.iter().filter(|a| a.value.span.start < call.after);
            let at = at - outside.count();
            put(c, call.list(c).and_then(|l| l.without(c, at)), &mut edits);
        }
    }
    // A call inside an argument that goes, goes with it.
    for list in edits.values_mut() {
        let all = list.clone();
        let inside = |e: &Edit, o: &Edit| o.from <= e.from && e.to <= o.to && o != e;
        list.retain(|e| !all.iter().any(|o| o.to > o.from && inside(e, o)));
    }
    checked(&programs, &mut edits)?;
    let mut changed = save(&programs, edits, write)?;
    changed.notes.extend(lost);
    Ok(changed)
}

/// Refused when the function's own code, a contract or an example uses the
/// parameter: what it should do without it is for the caller to say.
fn used(c: &Compiled, f: &Function, param: &Param, home: bool) -> Result<(), Refused> {
    let uses = c.resolution.uses.iter();
    let mut lines: Vec<usize> = uses
        .filter(|(at, def)| {
            let same = c.resolution.defs[**def].span == Some(param.name.span);
            same && (f.start..f.end).contains(*at) && **at != param.name.span.start
        })
        .map(|(at, _)| line_of(c, *at).1)
        .collect();
    lines.sort_unstable();
    lines.dedup();
    match lines.is_empty() || !home {
        true => Ok(()),
        false => {
            let s = if lines.len() == 1 { "" } else { "s" };
            let lines: Vec<String> = lines.iter().map(usize::to_string).collect();
            Err(Refused::Asked(format!(
                "`{}` is used on line{s} {} of {}: change that first",
                param.name.name,
                lines.join(", "),
                line_of(c, param.name.span.start).0
            )))
        }
    }
}

/// The path of the file byte `at` is in, and its line there.
fn line_of(c: &Compiled, at: u32) -> (String, usize) {
    let (path, _) = place(c, Span::new(at as usize, at as usize));
    let (text, start) = crate::navigate::file_text(c, at);
    let line = text[..(at - start) as usize].matches('\n').count() + 1;
    (shown(&path), line)
}

/// Whether `value` may do more than make a value.
fn calls_something(value: &Expr) -> bool {
    struct Calls(bool);
    impl VisitMut for Calls {
        fn expr(&mut self, e: &mut Expr) {
            self.0 |= matches!(e.kind, ExprKind::Call { .. });
            visit::walk_expr(self, e);
        }
    }
    let mut calls = Calls(false);
    calls.expr(&mut value.clone());
    calls.0
}

/// A function of the program: its name, its parameters and where it is.
struct Function {
    name: kavach_ast::Ident,
    params: Vec<Param>,
    start: u32,
    end: u32,
}

/// A call: its arguments, where its name is, and where it ends.
struct Call {
    args: Vec<Arg>,
    name: u32,
    after: u32,
    end: u32,
}

impl Call {
    /// What is between its brackets.
    fn list(&self, c: &Compiled) -> Option<List> {
        let inside = self.args.iter().map(|a| match &a.name {
            Some(name) => Span::new(name.span.start as usize, a.value.span.end as usize),
            None => a.value.span,
        });
        let inside = inside.filter(|s| s.start >= self.after);
        List::after(c, self.name, self.end, inside)
    }
}

/// What changes in one program.
struct Functions {
    /// The function, and those that must keep the same parameters: the
    /// methods that answer an interface's.
    declared: Vec<Function>,
    calls: Vec<Call>,
}

/// The function `name` in each of `programs`, with its calls.
fn functions(programs: &[Program], name: &str) -> Result<Vec<Functions>, Refused> {
    let (home, target) = find(programs, name)?;
    if !matches!(target.kind, "fn" | "method" | "on") {
        return Err(Refused::Asked(format!("`{}` is no function", target.full)));
    }
    let old = target.simple();
    let c = &programs[home].compiled;
    // A method that answers an interface's changes with all that do.
    let asks = |item: &Item| {
        let methods = match &item.kind {
            ItemKind::Interface(i) => &i.methods,
            ItemKind::Capability(k) => &k.methods,
            _ => return None,
        };
        let mut names = methods.iter().filter_map(|m| match &m.kind {
            ItemKind::Fn(f) if f.name.name == old => Some(f.name.span),
            _ => None,
        });
        let asked = names.next()?;
        let answers = related::related(c, asked.start, old).declared;
        answers.contains(&target.name).then_some(asked)
    };
    let asked = c.own_items().iter().find_map(asks);
    let (path, at) = place(c, asked.unwrap_or(target.name));
    let each = programs.iter().map(|p| {
        let c = &p.compiled;
        let mut out = Walk::default();
        if let Some(at) = here(c, &path, at) {
            out.declared = (related::related(c, at, old).declared.iter())
                .map(|s| s.start)
                .chain([at])
                .collect();
            let written = super::renames(c, at, old, old);
            out.written = written.into_iter().map(|(at, ..)| at).collect();
            // Where a file calls it otherwise too: `use shop.total as sum`.
            let uses = c.resolution.uses.iter();
            let named = uses.filter(|(_, def)| {
                let span = c.resolution.defs[**def].span;
                span.is_some_and(|s| out.declared.contains(&s.start))
            });
            out.written.extend(named.map(|(at, _)| *at));
            out.functions(&c.file.items);
            visit::walk_file(&mut out, &mut c.file.clone());
            out.found.calls.retain(|call| c.is_own(call.name));
        }
        out.found
    });
    Ok(each.collect())
}

struct Walk {
    declared: BTreeSet<u32>,
    written: BTreeSet<u32>,
    found: Functions,
}

impl Default for Walk {
    fn default() -> Walk {
        Walk {
            declared: BTreeSet::new(),
            written: BTreeSet::new(),
            found: Functions {
                declared: Vec::new(),
                calls: Vec::new(),
            },
        }
    }
}

impl Walk {
    fn functions(&mut self, items: &[Item]) {
        for item in items {
            match &item.kind {
                ItemKind::Fn(f) => self.function(f, item.span),
                ItemKind::Type(t) => {
                    if let TypeBody::Record(r) = &t.body {
                        self.functions(&r.methods);
                    }
                }
                ItemKind::Interface(i) => self.functions(&i.methods),
                ItemKind::Capability(k) => self.functions(&k.methods),
                ItemKind::Extend(e) => self.functions(&e.methods),
                ItemKind::Agent(a) => {
                    for m in &a.members {
                        if let AgentMember::On(f) = m {
                            self.function(f, item.span);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn function(&mut self, f: &FnDecl, span: Span) {
        if self.declared.contains(&f.name.span.start) {
            self.found.declared.push(Function {
                name: f.name.clone(),
                params: f.params.clone(),
                start: span.start,
                end: span.end,
            });
        }
    }
}

impl VisitMut for Walk {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call { callee, args, .. } = &e.kind
            && let ExprKind::Name(name) | ExprKind::Field { name, .. } = &callee.kind
            && self.written.contains(&name.span.start)
        {
            self.found.calls.push(Call {
                args: args.clone(),
                name: name.span.start,
                after: name.span.end,
                end: e.span.end,
            });
        }
        visit::walk_expr(self, e);
    }
}

fn param_span(p: &Param) -> Span {
    let ty = p.ty.as_ref().map(|t| t.span.end);
    let end = p.default.as_ref().map(|d| d.span.end).or(ty);
    Span::new(
        p.name.span.start as usize,
        end.unwrap_or(p.name.span.end) as usize,
    )
}

/// Puts `edit`, in the combined source of `c`, with its file's.
fn put(c: &Compiled, edit: Option<Edit>, edits: &mut Edits) {
    let Some(edit) = edit else { return };
    let (path, from) = place(c, Span::new(edit.from, edit.from));
    list_of(edits, &path).push(Edit {
        to: from + edit.to - edit.from,
        from,
        text: edit.text,
    });
}

/// `edits` in the combined source of `c`, each as the length of the old
/// text and of the new.
fn in_all(c: &Compiled, edits: &Edits) -> Vec<(usize, usize, usize)> {
    let mut out: Vec<(usize, usize, usize)> = (edits.iter())
        .filter_map(|(path, list)| Some((here(c, path, 0)? as usize, list)))
        .flat_map(|(start, list)| {
            (list.iter()).map(move |e| (start + e.from, e.to - e.from, e.text.len()))
        })
        .collect();
    out.sort_unstable();
    out
}
