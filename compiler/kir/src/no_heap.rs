// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `no_heap` profile of a board build (spec 10.19, decision 0222):
//! every function `main` reaches, read as lowered, before any optional
//! pass, so an optimization never decides whether a program builds. A
//! value it doesn't allow, or a run-time operation the board's runtime
//! (`runtime/bare`) doesn't have, is an error at its line. An error in
//! the standard library's code is reported at the call into it.

use crate::{Block, Expr, ExprKind, FuncId, Program, RtOp, Shape, Stmt, Type};

/// The run-time operations a board has, besides those that are only
/// loads and stores the backend writes itself.
const ON_A_BOARD: &[RtOp] = &[
    RtOp::PanicText,
    RtOp::PtrRead,
    RtOp::PtrWrite,
    RtOp::PtrReadVolatile,
    RtOp::PtrWriteVolatile,
];

/// Takes out what every program's start does that a board has no use
/// for: the text `--version` prints (spec 10.5), which is made on the
/// heap. A board program has no command line.
pub fn strip_start(program: &mut Program) {
    let entry = &mut program.functions[program.entry as usize];
    entry.body.stmts.retain(|s| {
        !matches!(
            s,
            Stmt::Expr(Expr {
                kind: ExprKind::Rt(RtOp::CliVersion, _),
                ..
            })
        )
    });
}

/// Each line that needs what a board doesn't have, with why, once per
/// line, in the order of the lines.
pub fn check(program: &Program) -> Vec<(u32, String)> {
    let mut found = Found {
        program,
        out: Vec::new(),
        seen: vec![false; program.functions.len()],
    };
    found.function(program.entry, None);
    found.out.sort_by_key(|(line, _)| *line);
    found.out.dedup_by_key(|(line, _)| *line);
    found.out
}

struct Found<'a> {
    program: &'a Program,
    out: Vec<(u32, String)>,
    seen: Vec<bool>,
}

impl Found<'_> {
    /// Function `f`, reached through a call at `via` (its line and the
    /// function's name) when that call is in the program's own code.
    fn function(&mut self, f: FuncId, via: Option<(u32, &str)>) {
        if std::mem::replace(&mut self.seen[f as usize], true) {
            return;
        }
        let func = &self.program.functions[f as usize];
        if func.external.is_some() {
            return;
        }
        if func.fails {
            self.error(func.line, via, "a function that can fail (`!`)".into());
        }
        self.block(&func.body, via);
    }

    fn block(&mut self, block: &Block, via: Option<(u32, &str)>) {
        for s in &block.stmts {
            self.stmt(s, via);
        }
        if let Some(e) = &block.value {
            self.expr(e, via);
        }
    }

    fn stmt(&mut self, s: &Stmt, via: Option<(u32, &str)>) {
        let mut exprs: Vec<&Expr> = Vec::new();
        match s {
            Stmt::Let(_, e) | Stmt::Expr(e) | Stmt::Return(Some(e)) => exprs.push(e),
            Stmt::LetResult { call, .. } => exprs.push(call),
            Stmt::Check { cond, .. } => exprs.push(cond),
            Stmt::While { cond, body } => {
                exprs.push(cond);
                self.block(body, via);
            }
            Stmt::ForRange {
                start, end, body, ..
            } => {
                exprs.extend([start, end]);
                self.block(body, via);
            }
            Stmt::ForEach { body, .. } => self.block(body, via),
            Stmt::Print(parts) => exprs.extend(parts.iter().filter_map(|p| match p {
                crate::PrintPart::Value(e) => Some(e),
                crate::PrintPart::Text(_) => None,
            })),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue => {}
        }
        for e in exprs {
            self.expr(e, via);
        }
    }

    fn expr(&mut self, x: &Expr, via: Option<(u32, &str)>) {
        match &x.kind {
            // `panic(`…`)`: its parts are written one by one.
            ExprKind::Rt(RtOp::PanicText, args) => {
                for part in parts_of(&args[0]) {
                    match part.kind {
                        ExprKind::Str(_) => {}
                        _ => self.expr(part, via),
                    }
                }
                return;
            }
            ExprKind::Rt(op, _) if !ON_A_BOARD.contains(op) => {
                self.error(x.line, via, format!("`{op:?}`, which a board doesn't have"));
            }
            ExprKind::Closure { .. } | ExprKind::CallValue(..) => {
                self.error(x.line, via, "a function used as a value".into());
            }
            ExprKind::Call(f, _) => {
                let callee = &self.program.functions[*f as usize];
                let into_std = !self.program.in_std(x.line) && self.program.in_std(callee.line);
                let next = match (via, into_std) {
                    (Some(v), _) => Some(v),
                    (None, true) => Some((x.line, callee.name.as_str())),
                    (None, false) => None,
                };
                self.function(*f, next);
            }
            _ => {}
        }
        if let Type::Ref(_) = x.ty {
            let why = self.why_ref(x.ty);
            self.error(x.line, via, why);
        }
        let (exprs, blocks) = kids(x);
        for e in exprs {
            self.expr(e, via);
        }
        for b in blocks {
            self.block(b, via);
        }
    }

    /// Why a value of type `t` can't be on a board.
    fn why_ref(&self, t: Type) -> String {
        let Type::Ref(id) = t else {
            return "this value".into();
        };
        match &self.program.shapes[id as usize] {
            Shape::Str => "text made while running".into(),
            Shape::List(_) => "a list without a limit known when building".into(),
            Shape::Map(..) | Shape::Set(_) => "a dict or a set".into(),
            Shape::Bytes => "`Bytes`".into(),
            Shape::Decimal | Shape::BigInt => "a `Decimal` or `BigInt`".into(),
            Shape::Shared(_) => "a `Shared` value".into(),
            Shape::Func(..) | Shape::Closure(_) | Shape::Iface { .. } => {
                "a function or interface value".into()
            }
            Shape::Task(_) | Shape::Channel(_) => "a task or a channel".into(),
            Shape::Record { .. } | Shape::Tuple(_) | Shape::Union { .. } | Shape::Optional(_) => {
                "a record, tuple, union or optional, which boards don't keep by value yet".into()
            }
            _ => "this kind of value".into(),
        }
    }

    fn error(&mut self, line: u32, via: Option<(u32, &str)>, what: String) {
        let (line, text) = match via {
            Some((at, name)) => (
                at,
                format!(
                    "`{name}` needs {what}, which needs the heap or an operating system; a board has neither (spec 10.19)"
                ),
            ),
            None => (
                line,
                format!(
                    "{what} needs the heap or an operating system; a board has neither (spec 10.19)"
                ),
            ),
        };
        self.out.push((line, text));
    }
}

/// The expressions and blocks right inside `e`.
fn kids(e: &Expr) -> (Vec<&Expr>, Vec<&Block>) {
    use ExprKind as K;
    match &e.kind {
        K::Assign(_, x)
        | K::Unary(_, x)
        | K::Convert(x, _)
        | K::Some(x)
        | K::IsSome(x)
        | K::Unwrap(x)
        | K::GetField(x, _)
        | K::HasVariant(x, _)
        | K::Parse(x)
        | K::Fail(x) => (vec![x], vec![]),
        K::Binary(_, a, b)
        | K::Fast(_, a, b)
        | K::And(a, b)
        | K::Or(a, b)
        | K::Index(a, b)
        | K::InRange(a, b)
        | K::Context(a, b)
        | K::SetField(a, _, b) => (vec![a, b], vec![]),
        K::Format(items)
        | K::List(items)
        | K::Tuple(items)
        | K::Call(_, items)
        | K::Rt(_, items)
        | K::Record { fields: items, .. }
        | K::Closure {
            captures: items, ..
        } => (items.iter().collect(), vec![]),
        K::CallValue(callee, args) => (std::iter::once(&**callee).chain(args).collect(), vec![]),
        K::Map(pairs) => (pairs.iter().flat_map(|(k, v)| [k, v]).collect(), vec![]),
        K::If(cond, then, otherwise) => (vec![cond], vec![then, otherwise]),
        K::Block(b) => (vec![], vec![b]),
        K::Fallback(fast, slow) => (vec![], vec![fast, slow]),
        _ => (vec![], vec![]),
    }
}

/// The parts of a panic's message: a template's, or the text itself.
fn parts_of(e: &Expr) -> Vec<&Expr> {
    match &e.kind {
        ExprKind::Format(items) => items.iter().collect(),
        _ => vec![e],
    }
}

#[cfg(test)]
mod tests;
