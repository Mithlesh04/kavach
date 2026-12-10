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
    RtOp::InoutStash,
    RtOp::InoutTake,
    RtOp::BoardBuffer,
    RtOp::BoardPrint,
    RtOp::BoardSpawn,
    RtOp::BoardSetArg,
    RtOp::BoardArg,
    RtOp::BoardDone,
    RtOp::BoardResult,
    RtOp::BoardWait,
    RtOp::BoardMark,
    RtOp::BoardJoin,
    RtOp::BoardCancelling,
    RtOp::BoardWaitRoom,
    RtOp::BoardWaitItem,
    RtOp::BoardCapture,
    RtOp::BoardCaptured,
    RtOp::BoardText,
    RtOp::BoardLiteral,
    RtOp::BoardTextEq,
    RtOp::BoardTextChars,
    RtOp::BoardTextHas,
    RtOp::BoardTextOffset,
    RtOp::BoardCharAt,
    RtOp::BoardCharWidth,
    RtOp::BoardQuoted,
    RtOp::BoardTryRoom,
    RtOp::BoardTryItem,
];

/// Takes out what every program's start does that a board has no use
/// for: the text `--version` prints (spec 10.5), which is made on the
/// heap, as a board program has no command line; and the registration
/// of each standard library type's `drop` (6.1), as such a type holds
/// what an operating system gives (a file, a socket), and the call
/// that would make one is refused at its own line.
pub fn strip_start(program: &mut Program) {
    // With tasks, `main` runs the program's own `main` as its body.
    for i in 0..program.functions.len() {
        let stmts = &program.functions[i].body.stmts;
        let kept: Vec<bool> = stmts.iter().map(|s| !started(program, s)).collect();
        let mut kept = kept.into_iter();
        (program.functions[i].body.stmts).retain(|_| kept.next().unwrap_or(true));
    }
}

/// Whether `s` is one of the start's statements `strip_start` takes out.
fn started(program: &Program, s: &Stmt) -> bool {
    let Stmt::Expr(Expr {
        kind: ExprKind::Rt(op, args),
        ..
    }) = s
    else {
        return false;
    };
    match op {
        RtOp::CliVersion => true,
        // Its closure's function calls the type's `drop`.
        RtOp::DropRegister => match args.get(1).map(|a| &a.kind) {
            Some(ExprKind::Closure { func, .. }) => {
                let body = &program.functions[*func as usize].body;
                crate::walk::any_in_block(
                    body,
                    &mut |x| matches!(x.kind, ExprKind::Call(f, _) if program.in_std(program.functions[f as usize].line)),
                )
            }
            _ => false,
        },
        _ => false,
    }
}

/// Each line that needs what a board doesn't have, with why, once per
/// line, in the order of the lines.
pub fn check(program: &Program) -> Vec<(u32, String)> {
    let mut found = Found {
        program,
        out: Vec::new(),
        seen: vec![false; program.functions.len()],
        line: 1,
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
    /// The line of the code being read: an expression the compiler made
    /// without a line of its own (0) is reported there.
    line: u32,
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
        let outer = self.line;
        if func.line != 0 {
            self.line = func.line;
        }
        self.block(&func.body, via);
        self.line = outer;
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
        let outer = self.line;
        if x.line != 0 {
            self.line = x.line;
        }
        self.expr_at(x, via);
        self.line = outer;
    }

    fn expr_at(&mut self, x: &Expr, via: Option<(u32, &str)>) {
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
            ExprKind::Rt(RtOp::BoardPrint, args) if matches!(args[0].kind, ExprKind::Str(_)) => {
                return;
            }
            // A task's starter, by its address (`by_value/tasks.rs`).
            ExprKind::Rt(RtOp::BoardSpawn, args) => {
                if let ExprKind::Closure { func, .. } = args[0].kind {
                    self.function(func, via);
                }
                return;
            }
            ExprKind::Rt(op, _) if !ON_A_BOARD.contains(op) => {
                self.error(x.line, via, called(*op));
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
        let (exprs, blocks) = crate::walk::kids(x);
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
                "a record, tuple, union or optional that holds something on the heap".into()
            }
            _ => "this kind of value".into(),
        }
    }

    fn error(&mut self, line: u32, via: Option<(u32, &str)>, what: String) {
        let line = if line == 0 { self.line } else { line };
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

/// What a call of `op` is, as the program wrote it: `fs.exists`, or
/// `List.push`, from the built-in catalog.
fn called(op: RtOp) -> String {
    match crate::catalog::BUILTINS.iter().find(|b| b.op == Some(op)) {
        Some(b) => format!("`{}.{}`", b.recv, b.name),
        None => "this call".into(),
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
