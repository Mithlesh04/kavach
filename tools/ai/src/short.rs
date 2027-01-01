// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach outline --short` (spec 13.13): a line for each declaration, its
//! lines first, without doc comments, contracts and bodies.

use kavach_ast::{AgentMember, FnDecl, Ident, Item, ItemKind, Span, TypeBody};

/// How much of a constant's or an alias's code a line shows.
const LONG: usize = 100;

pub(crate) fn short(src: &str, items: &[Item]) -> String {
    let uses: Vec<String> = (items.iter())
        .filter(|i| matches!(i.kind, ItemKind::Use(_)))
        .map(|i| on_one_line(src, i.span))
        .map(|u| u.trim_start_matches("use ").to_string())
        .collect();
    let mut out = match uses.is_empty() {
        true => String::new(),
        false => format!("use {}\n", uses.join(", ")),
    };
    let mut statements = 0;
    for item in items {
        match &item.kind {
            ItemKind::Use(_) => {}
            ItemKind::Stmt(s) if kavach_resolver::module_const(s).is_none() => statements += 1,
            _ => line(src, item, "", &mut out),
        }
    }
    if statements > 0 {
        out += &format!("// {statements} top-level statement(s) run as `main`\n");
    }
    out
}

/// `12-14 pub fn total(orders: [Order]) -> Int`, then the methods of a type,
/// each on a line of its own.
fn line(src: &str, item: &Item, indent: &str, out: &mut String) {
    let head = |name: &Ident| {
        let start = code_start(src, item.span.start as usize);
        let after = name.span.end as usize;
        let to = src[after..item.span.end as usize].find('{');
        let to = to.map_or(item.span.end as usize, |i| after + i);
        collapsed(&src[start..to])
    };
    let (text, inner): (String, &[Item]) = match &item.kind {
        ItemKind::Fn(f) => (
            signature(
                src,
                (
                    code_start(src, item.span.start as usize),
                    item.span.end as usize,
                ),
                f,
            ),
            &[],
        ),
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) if !r.distinct => {
                let fields: Vec<String> = (r.fields.iter())
                    .map(|f| {
                        let marks = [
                            (f.is_read, "pub(read) "),
                            (f.is_pub && !f.is_read, "pub "),
                            (f.is_secret, "secret "),
                        ];
                        let marks: String = marks.iter().filter(|m| m.0).map(|m| m.1).collect();
                        let end = kavach_lsp::field_end(f);
                        let code = Span {
                            start: f.name.span.start,
                            end,
                        };
                        marks + &on_one_line(src, code)
                    })
                    .collect();
                let fields = match fields.is_empty() {
                    true => "{}".to_string(),
                    false => format!("{{ {} }}", fields.join(", ")),
                };
                (format!("{} {fields}", head(&t.name)), &r.methods)
            }
            _ => (cut(on_one_line(src, code_of(src, item.span))), &[]),
        },
        ItemKind::Interface(i) => (head(&i.name), &i.methods),
        ItemKind::Capability(c) => (head(&c.name), &c.methods),
        ItemKind::Agent(a) => (head(&a.name), &[]),
        ItemKind::Extend(e) => (format!("extend {}", e.target.span.text(src)), &e.methods),
        ItemKind::Test(t) => (format!("test {}", t.name.span.text(src)), &[]),
        _ => (cut(on_one_line(src, code_of(src, item.span))), &[]),
    };
    *out += &format!("{indent}{} {text}\n", lines(src, item.span));
    for m in inner {
        line(src, m, "  ", out);
    }
    if let ItemKind::Agent(a) = &item.kind {
        for m in &a.members {
            if let AgentMember::On(f) = m {
                let end = f.body.as_ref().map_or(f.name.span.end, |b| b.span.end);
                let span = Span {
                    start: f.name.span.start,
                    end,
                };
                let code = signature(src, (span.start as usize, span.end as usize), f);
                *out += &format!("  {} on {code}\n", lines(src, span));
            }
        }
    }
}

/// `fn total(orders: [Order]) -> Int ! Error uses Net`, of the function at
/// the bytes `start..end`.
fn signature(src: &str, (start, end): (usize, usize), f: &FnDecl) -> String {
    let clauses = (f.requires.iter().chain(&f.ensures)).map(|e| e.span.start);
    let clauses = clauses.chain(f.examples.iter().map(|x| x.expr.span.start));
    // A clause starts its line; what comes first on the line says which.
    let first = clauses.map(|at| src[..at as usize].rfind('\n').map_or(0, |i| i + 1));
    let body = f.body.as_ref().map(|b| b.span.start as usize);
    let end = first
        .chain(body)
        .filter(|at| *at > start)
        .min()
        .unwrap_or(end);
    collapsed(&src[start..end])
}

/// Where the code of an item starts, after its doc comment.
fn code_start(src: &str, start: usize) -> usize {
    crate::parts::after_docs(src, start, src.len())
}

fn code_of(src: &str, span: Span) -> Span {
    Span {
        start: code_start(src, span.start as usize) as u32,
        end: span.end,
    }
}

fn on_one_line(src: &str, span: Span) -> String {
    collapsed(span.text(src))
}

/// `code` on one line, without its comments.
fn collapsed(code: &str) -> String {
    let mut out = code.to_string();
    for (at, comment) in crate::find::comments(code).into_iter().rev() {
        out.replace_range(at..at + comment.len(), "");
    }
    let mut one = String::new();
    for line in out.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let line = words.join(" ");
        // `total(⏎ orders: [Order],⏎ )` is `total(orders: [Order])`.
        if line.starts_with([')', ']']) {
            one.truncate(one.trim_end_matches(',').len());
        } else if !line.is_empty() && !one.is_empty() && !one.ends_with(['(', '[']) {
            one.push(' ');
        }
        one += &line;
    }
    one
}

fn cut(text: String) -> String {
    match text.chars().count() > LONG {
        true => text.chars().take(LONG).chain(['…']).collect(),
        false => text,
    }
}

/// `12-14`, or `12`.
fn lines(src: &str, span: Span) -> String {
    let line = |at: u32| src[..at as usize].matches('\n').count() + 1;
    match (line(span.start), line(span.end)) {
        (a, b) if a == b => a.to_string(),
        (a, b) => format!("{a}-{b}"),
    }
}
