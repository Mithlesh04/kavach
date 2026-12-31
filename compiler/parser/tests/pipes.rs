// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x |> f(b)` is the call `f(x, b)` (spec 1.8, decision 0332): each piped
//! text must read as the plain one does.

mod common;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::{Expr, ExprKind, Span};
use std::path::{Path, PathBuf};

/// `src` as a function's one statement, after its `{` line.
fn wrapped(src: &str) -> String {
    format!("fn main() {{\n{src}\n}}")
}

fn expr_text(src: &str) -> String {
    common::tree(&wrapped(src))
}

#[test]
fn a_pipe_is_the_call_it_stands_for() {
    for (piped, plain) in [
        ("x |> f()", "f(x)"),
        ("x |> f(b)", "f(x, b)"),
        ("x |> f(b, by: 2)", "f(x, b, by: 2)"),
        ("x |> f(by: 2)", "f(x, by: 2)"),
        ("x |> f() |> g(2) |> h()", "h(g(f(x), 2))"),
        // What may be called.
        ("x |> math.sqrt()", "math.sqrt(x)"),
        ("x |> a.b.c(1)", "a.b.c(x, 1)"),
        ("x |> self.add()", "self.add(x)"),
        ("x |> json.decode<User>()", "json.decode<User>(x)"),
        ("x |> id<Int>()", "id<Int>(x)"),
        ("x |> Shared<Int>.of()", "Shared<Int>.of(x)"),
        ("x |> Int()", "Int(x)"),
        ("x |> steps[0]()", "steps[0](x)"),
        ("x |> steps[pick(1)](2)", "steps[pick(1)](x, 2)"),
        ("x |> steps[a |> f()]()", "steps[f(a)](x)"),
        ("x |> t.0()", "t.0(x)"),
        ("x |> (n => n + 1)()", "(n => n + 1)(x)"),
        (
            "x |> (if a { f } else { g })()",
            "(if a { f } else { g })(x)",
        ),
        // The value goes into the first call, and the rest goes on.
        ("x |> f().trim()", "f(x).trim()"),
        ("x |> f(1)(2)", "f(x, 1)(2)"),
        ("x |> (shop.cart()).add()", "(shop.cart()).add(x)"),
        ("x |> f()[0]", "f(x)[0]"),
        ("x |> f().name.g(y)", "f(x).name.g(y)"),
        ("x |> f()?.name", "f(x)?.name"),
        ("x |> f() with { a: 1 }", "f(x) with { a: 1 }"),
        ("x |> f(g(1), h())", "f(x, g(1), h())"),
        ("x |> f(y |> g())", "f(x, g(y))"),
        // `try`, `context` and `catch`.
        ("x |> try f(1)", "try f(x, 1)"),
        ("x |> try f() |> g()", "g(try f(x))"),
        ("x |> f() |> try g() |> try h()", "try h(try g(f(x)))"),
        ("try f(x) |> g()", "g(try f(x))"),
        (
            "x |> try f() context \"a\" |> g()",
            "g(try f(x) context \"a\")",
        ),
        ("x |> f() catch 0", "f(x) catch 0"),
        ("x |> f() |> g() catch e => h(e)", "g(f(x)) catch e => h(e)"),
        ("a catch b |> f()", "a catch f(b)"),
        ("(a catch b) |> f()", "f(a catch b)"),
        // Every other operator binds tighter.
        ("a + b |> f()", "f(a + b)"),
        ("a - b * c |> f()", "f(a - b * c)"),
        ("a ** b |> f()", "f(a ** b)"),
        ("a @ b |> f()", "f(a @ b)"),
        ("a << b |> f()", "f(a << b)"),
        ("a & b ^ c | d |> f()", "f(a & b ^ c | d)"),
        ("0..n |> f()", "f(0..n)"),
        ("0..=n |> f()", "f(0..=n)"),
        ("a == b |> f()", "f(a == b)"),
        ("a < b <= c |> f()", "f(a < b <= c)"),
        ("a is Circle |> f()", "f(a is Circle)"),
        ("a and b or c |> f()", "f(a and b or c)"),
        ("a ?? b |> f()", "f(a ?? b)"),
        ("-x |> f()", "f(-x)"),
        ("not x |> f()", "f(not x)"),
        ("~x |> f()", "f(~x)"),
        ("-7 |> f()", "f(-7)"),
        ("a.b(1).c |> f()", "f(a.b(1).c)"),
        ("a?.b(1) |> f()", "f(a?.b(1))"),
        ("a with { b: 1 } |> f()", "f(a with { b: 1 })"),
        // In parentheses it is a value as any other.
        ("(x |> f()) + 1", "(f(x)) + 1"),
        ("1 + (x |> f())", "1 + (f(x))"),
        ("not (x |> f()) and y", "not (f(x)) and y"),
        // Where an expression ends.
        ("y => y |> f()", "y => f(y)"),
        ("xs.map(y => y |> f(1))", "xs.map(y => f(y, 1))"),
        ("xs |> f(.name)", "f(xs, .name)"),
        ("xs |> f(y => y + 1)", "f(xs, y => y + 1)"),
        ("return x |> f()", "return f(x)"),
        ("fail x |> f()", "fail f(x)"),
        ("spawn f(x) |> g()", "g(spawn f(x))"),
        ("[x |> f(), y |> g()]", "[f(x), g(y)]"),
        ("(x |> f(), y)", "(f(x), y)"),
        ("(a: x |> f())", "(a: f(x))"),
        ("f(x |> g(), n: y |> h())", "f(g(x), n: h(y))"),
        ("xs[x |> f()]", "xs[f(x)]"),
        ("xs[x |> f():y |> g()]", "xs[f(x):g(y)]"),
        ("`a {x |> f()} b`", "`a {f(x)} b`"),
        ("if x |> f() { 1 } else { 2 }", "if f(x) { 1 } else { 2 }"),
        (
            "match x |> f() { 1 => y |> g(), _ => 2 }",
            "match f(x) { 1 => g(y), _ => 2 }",
        ),
        ("if a { 1 } else { 2 } |> f()", "f(if a { 1 } else { 2 })"),
        // Over lines (spec 1.1).
        ("x\n    |> f()\n    |> g()", "g(f(x))"),
        ("x |>\n    f() |>\n    g()", "g(f(x))"),
        (
            "x\n    // why\n    |> f()\n    .trim()\n    |> g()",
            "g(f(x).trim())",
        ),
        ("x|>f()|>g()", "g(f(x))"),
        ("(\n    x\n    |> f()\n)", "(f(x))"),
    ] {
        assert_eq!(expr_text(piped), expr_text(plain), "{piped}");
    }
}

/// `.name |> f(1)` as an argument is one dot lambda: `x => f(x.name, 1)`.
#[test]
fn a_dot_lambda_holds_the_whole_pipe() {
    assert_eq!(
        expr_text("xs.map(.name |> f(1))"),
        "(fn main () {(call (. xs map) (dot-fn (call f (. it name) 1)))})"
    );
}

/// What each expression covers, the outer ones first.
#[derive(Default)]
struct Spans(Vec<Span>);

impl VisitMut for Spans {
    fn expr(&mut self, e: &mut Expr) {
        self.0.push(e.span);
        walk_expr(self, e);
    }
}

#[test]
fn a_pipe_covers_its_whole_text() {
    for src in ["x |> f(b)", "a + b |> f() |> g(1)", "x |> try f()"] {
        let src = wrapped(src);
        let mut spans = Spans::default();
        walk_file(&mut spans, &mut kavach_parser::parse(&src).file);
        assert_eq!(wrapped(spans.0[0].text(&src)), src);
    }
}

#[test]
fn what_isnt_a_call_is_refused() {
    for (src, wants) in [
        ("x |> f", "write `|> f()`"),
        ("x |> math.sqrt", "write `|> math.sqrt()`"),
        ("x |> f |> g()", "write `|> f()`"),
        ("x |> 3", "needs a call after it"),
        ("x |> steps[0]", "needs a call after it"),
        ("x |> n => n + 1", "not a lambda"),
        ("x |> steps[f()]", "needs a call after it"),
        ("x |> .trim()", "write `x.trim()`"),
        ("x |> ?.trim()", "write `x?.trim()`"),
        ("x |> -f()", "write `-(x |> f())`"),
        ("x |> not f()", "write `not (x |> f())`"),
        ("x |> spawn f()", "write `spawn f(x)`"),
        ("x |> f() + 1", "write `(x |> f()) + …`"),
        ("x |> f() ** 2", "write `(x |> f()) ** …`"),
        ("x |> f() == 1", "write `(x |> f()) == …`"),
        ("x |> f() and y", "write `(x |> f()) and …`"),
        ("x |> f() ?? y", "write `(x |> f()) ?? …`"),
        ("x |> f() | y", "write `(x |> f()) | …`"),
        ("x |> f() is Circle", "write `(x |> f()) is …`"),
        ("x |>", "expected an expression"),
    ] {
        let errors = common::errors(&wrapped(src));
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        assert!(errors[0].contains(wants), "{src}: {errors:?}");
    }
}

/// A call `f(a, b)` that can be written `(a) |> f(b)`.
#[derive(Clone, Copy)]
struct Call {
    whole: Span,
    /// Where what it calls ends, when a call in that must be left alone:
    /// `a.len().min(b)` is `b |> (a.len().min)()`.
    held: Option<u32>,
    /// Where its `(` ends.
    open: u32,
    first: Span,
}

struct Calls<'a>(&'a str, Vec<Call>);

impl VisitMut for Calls<'_> {
    fn expr(&mut self, e: &mut Expr) {
        // A block after the call belongs to it: `log.span("load") { … }`.
        if let ExprKind::Scoped { call, body } = &mut e.kind {
            kavach_ast::visit::walk_expr(self, call);
            for s in &mut body.stmts {
                self.stmt(s);
            }
            return;
        }
        if let ExprKind::Call { callee, args, generics } = &e.kind
            && let Some(first) = args.first().filter(|a| a.name.is_none())
            && !matches!(first.value.kind, ExprKind::DotLambda(_))
            && callee.span.start == e.span.start
            && !starts_with_dot(callee)
            // `on cores xs.sum(f)` takes the call itself (spec 4.9).
            && !self.0[..e.span.start as usize].ends_with("on cores ")
            && (generics.is_empty() || !holds_call(callee))
            && first.value.span.start > callee.span.end
        {
            let between = Span {
                start: callee.span.end,
                end: first.value.span.start,
            };
            let between = between.text(self.0).trim_end();
            // Not `sql"…{x}"`, nor a call with a comment before its value.
            if between.ends_with('(') && !between.contains("//") {
                let open = callee.span.end + between.len() as u32;
                let first = first.value.span;
                let whole = e.span;
                let held = holds_call(callee).then_some(callee.span.end);
                self.1.push(Call {
                    whole,
                    held,
                    open,
                    first,
                });
            }
        }
        walk_expr(self, e);
    }
}

/// Whether a call comes before the end of `e`: `a.len().min`.
fn holds_call(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Field { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Index { base, .. }
        | ExprKind::With { base, .. } => holds_call(base),
        ExprKind::Call { .. } | ExprKind::IfLet { .. } => true,
        _ => false,
    }
}

/// Whether `e` starts at a `?.`, or at a dot lambda's `.`: its text isn't
/// a whole expression.
fn starts_with_dot(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Name(n) => n.name == "?",
        ExprKind::It => true,
        ExprKind::Field { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Index { base, .. }
        | ExprKind::With { base, .. } => starts_with_dot(base),
        ExprKind::Call { callee, .. } => starts_with_dot(callee),
        _ => false,
    }
}

/// `src[from..to]`, each call in it piped, the inner ones too.
fn piped(src: &str, calls: &[Call], from: u32, to: u32) -> String {
    let inside = |c: &&Call| c.whole.start >= from && c.whole.end <= to;
    let outer = (calls.iter().filter(inside))
        .min_by_key(|c| (c.whole.start, std::cmp::Reverse(c.whole.end)));
    let Some(c) = outer else {
        return src[from as usize..to as usize].to_string();
    };
    // The others: not this one, which may be all of `from..to`.
    let rest: Vec<Call> = (calls.iter().copied())
        .filter(|o| (o.whole.start, o.whole.end) != (c.whole.start, c.whole.end))
        .collect();
    let part = |a: u32, b: u32| piped(src, &rest, a, b);
    let after = part(c.first.end, c.whole.end);
    let after = after.trim_start().strip_prefix(',').unwrap_or(&after);
    let called = match c.held {
        Some(end) => format!("({}){}", part(c.whole.start, end), part(end, c.open)),
        None => part(c.whole.start, c.open),
    };
    format!(
        "{}(({}) |> {called}{after}){}",
        &src[from as usize..c.whole.start as usize],
        part(c.first.start, c.first.end),
        part(c.whole.end, to),
    )
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}

/// Every call of every program in the repository, written with `|>`, reads
/// as the call it was. With `KAVACH_PIPE_FILES` set, the files are
/// rewritten in place too, so every other suite can run on them.
#[test]
fn every_call_reads_the_same_with_a_pipe() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    for dir in ["stdlib", "tests/conformance", "examples"] {
        files(&root.join(dir), &mut all);
    }
    let (mut count, mut wrong) = (0, Vec::new());
    for path in all {
        let src = std::fs::read_to_string(&path)
            .expect("read")
            .replace("\r\n", "\n");
        let mut plain = kavach_parser::parse(&src);
        if !plain.errors.is_empty() {
            continue;
        }
        let mut calls = Calls(&src, Vec::new());
        walk_file(&mut calls, &mut plain.file);
        let calls = calls.1;
        count += calls.len();
        let text = piped(&src, &calls, 0, src.len() as u32);
        let parsed = kavach_parser::parse(&text);
        let shown = path.display();
        if let Some(e) = parsed.errors.first() {
            let line = common::line_of(&text, e.span.start as usize);
            wrong.push(format!("{shown}: {line}: {}", e.message));
        } else if common::tree(&text) != common::tree(&src) {
            let (a, b) = (common::tree(&src), common::tree(&text));
            let at = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
            let near =
                |t: &str| -> String { t.chars().skip(at.saturating_sub(60)).take(120).collect() };
            wrong.push(format!(
                "{shown}: another tree:\n  {}\n  {}",
                near(&a),
                near(&b)
            ));
        } else if std::env::var_os("KAVACH_PIPE_FILES").is_some() {
            std::fs::write(&path, text).expect("write");
        }
    }
    assert!(count > 10_000, "only {count} calls");
    let shown = wrong[..wrong.len().min(30)].join("\n");
    assert!(wrong.is_empty(), "{} of them:\n{shown}", wrong.len());
}
