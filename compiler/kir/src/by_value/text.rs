// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text kept by value on a board (`by_value.rs`, spec 10.19): a text
//! variable is two leaves, its length in bytes and its bytes' address. A
//! variable given only literals, or other such variables, points at the
//! literal's bytes in read-only data. One given a `String<max: n>`'s
//! text (`RtOp::StrFit`) has a room of its own, in the frame of its
//! function, as large as the most any value given to it holds: the text
//! is written into it piece by piece, as `print` writes a template
//! (`RtOp::BoardCapture`), so no text is made. `s += part` writes on
//! after what is there.

use super::list_checks::panic;
use super::lists::{cmp, if_then, int, rt, text};
use super::{Rewriter, local};
use crate::{BinOp, Expr, ExprKind as K, Function, Local, PrintPart, RtOp, Shape, Stmt, Type};

impl Rewriter<'_, '_> {
    pub(super) fn is_text(&self, t: Type) -> bool {
        matches!(self.layouts.shape(t), Some(Shape::Str))
    }

    /// Whether `l` is a text variable kept by value.
    pub(super) fn text_local(&self, l: Local) -> bool {
        self.was.get(&l).is_some_and(|t| self.is_text(*t))
    }

    /// Splits `f`'s text variables into their leaves, and sets aside a
    /// room for each that holds text written while running
    /// (`text_info.rs`), at the function's start.
    pub(super) fn texts(&mut self, f: &Function, out: &mut Vec<Stmt>) {
        let texts: Vec<Local> = (0..f.locals.len() as Local)
            .filter(|l| self.is_text(f.locals[*l as usize]))
            .collect();
        for &l in &texts {
            let leaves = vec![self.new_local(Type::I64), self.new_local(Type::I64)];
            self.split.insert(l, leaves);
            self.was.insert(l, f.locals[l as usize]);
            self.locals[l as usize] = Type::I64;
        }
        for l in texts {
            let Some(info) = self.texts_of.get(&l).and_then(|t| t.first().copied()) else {
                continue;
            };
            let (false, Some(n)) = (info.kept, info.most) else {
                continue;
            };
            let room = self.new_local(Type::I64);
            out.push(Stmt::Let(
                room,
                rt(RtOp::BoardBuffer, vec![int(n, f.line)], Type::I64, f.line),
            ));
            self.text_rooms.insert(l, (room, n));
        }
    }

    /// `l = e` for a text variable `l`.
    pub(super) fn give_text(&mut self, l: Local, e: &Expr, out: &mut Vec<Stmt>) {
        let leaves = self.split[&l].clone();
        let Some(&(room, n)) = self.text_rooms.get(&l) else {
            let from = self.text_leaves(e, out);
            let info = self.texts_of.get(&l).and_then(|t| t.first().copied());
            if info.is_some_and(|i| !i.kept) {
                let why = "text whose size isn't known when building: give the variable a type `String<max: n>` (spec 10.19)";
                self.problem(e.line, why);
            }
            for (to, v) in leaves.into_iter().zip(from) {
                out.push(Stmt::Let(to, v));
            }
            return;
        };
        let (fit, inner) = fit_of(e);
        let Some(mut parts) = self.text_parts(inner) else {
            self.made_while_running(e);
            return;
        };
        let line = e.line;
        let me = |p: &PrintPart| matches!(p, PrintPart::Value(x) if matches!(x.kind, K::Local(m) | K::Move(m) if m == l));
        // `s += part`: written on after what is there.
        let mine = parts.iter().filter(|p| me(p)).count();
        let start = match parts.first().is_some_and(me) && mine == 1 {
            true => {
                parts.remove(0);
                local(leaves[0], Type::I64, line)
            }
            // `s = "x" + s`: what it had is copied aside first.
            false if parts.iter().any(me) => {
                let was = self.aside(l, &leaves, n, out);
                for p in &mut parts {
                    if me(p) {
                        *p = PrintPart::Value(was.clone());
                    }
                }
                int(0, line)
            }
            false => int(0, line),
        };
        let total = self.write_into(&parts, local(room, Type::I64, line), n, start, out, line);
        if let Some(max) = fit {
            out.push(too_long(&total, max));
        }
        out.push(Stmt::Let(leaves[0], total));
        out.push(Stmt::Let(leaves[1], local(room, Type::I64, line)));
    }

    /// Writes `parts` into the `n` bytes at `room`, from byte `start` on;
    /// gives how many bytes the text has, those that didn't fit too.
    fn write_into(
        &mut self,
        parts: &[PrintPart],
        room: Expr,
        n: i64,
        start: Expr,
        out: &mut Vec<Stmt>,
        line: u32,
    ) -> Expr {
        // Each value worked out first, so nothing it prints is written in.
        let parts: Vec<PrintPart> = (parts.iter())
            .map(|p| match p {
                PrintPart::Value(x) if !self.is_text(x.ty) && !self.layouts.split(x.ty) => {
                    let v = self.scalar_in(x, out);
                    PrintPart::Value(self.materialize(v, out))
                }
                p => p.clone(),
            })
            .collect();
        let mut writes = Vec::new();
        self.write_parts(&parts, out, &mut writes);
        let begin = rt(
            RtOp::BoardCapture,
            vec![room, int(n, line), start],
            Type::Unit,
            line,
        );
        out.push(Stmt::Expr(begin));
        out.extend(writes);
        let total = self.new_local(Type::I64);
        let end = rt(RtOp::BoardCaptured, Vec::new(), Type::I64, line);
        out.push(Stmt::Let(total, end));
        local(total, Type::I64, line)
    }

    /// The pieces text `e` is made of, as `print` takes them; `None` when
    /// it is made in a way a board doesn't write yet.
    fn text_parts(&self, e: &Expr) -> Option<Vec<PrintPart>> {
        match &e.kind {
            K::Str(t) => Some(vec![PrintPart::Text(t.clone())]),
            K::Local(_) | K::Move(_) if self.is_text(e.ty) => {
                Some(vec![PrintPart::Value(e.clone())])
            }
            K::Format(items) => {
                let mut out = Vec::new();
                for x in items {
                    match self.is_text(x.ty) {
                        true => out.extend(self.text_parts(x)?),
                        false => out.push(PrintPart::Value(x.clone())),
                    }
                }
                Some(out)
            }
            K::Binary(BinOp::Add, a, b) => {
                let mut out = self.text_parts(a)?;
                out.extend(self.text_parts(b)?);
                Some(out)
            }
            K::Rt(RtOp::StrFit, args) => self.text_parts(&args[0]),
            K::Block(b) if b.stmts.is_empty() => self.text_parts(b.value.as_ref()?),
            // Text a board reads where it is (`text_leaves`).
            K::GetField(..)
            | K::Index(..)
            | K::Call(..)
            | K::If(..)
            | K::Block(_)
            | K::Unwrap(_)
            | K::Rt(RtOp::StrSliceRange, _) => Some(vec![PrintPart::Value(e.clone())]),
            _ => None,
        }
    }

    /// The two leaves of text `e`, its length and its bytes' address.
    pub(super) fn text_leaves(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Vec<Expr> {
        let line = e.line;
        match &e.kind {
            K::Str(t) => {
                let at = rt(RtOp::BoardLiteral, vec![text(t, line)], Type::I64, line);
                vec![int(t.len() as i64, line), at]
            }
            K::Local(l) | K::Move(l) if self.split.contains_key(l) => (self.split[l].iter())
                .map(|l| local(*l, Type::I64, line))
                .collect(),
            K::Rt(RtOp::StrFit, args) if matches!(args[0].kind, K::Str(_)) => {
                self.text_leaves(&args[0], out)
            }
            // Text given to a `String<max: n>` where it is read: checked.
            K::Rt(RtOp::StrFit, args) if matches!(args[0].kind, K::Local(_) | K::Move(_)) => {
                let leaves = self.text_leaves(&args[0], out);
                if let K::Int(n) = args[1].kind {
                    out.push(too_long(&leaves[0], n as i64));
                }
                leaves
            }
            // Made where it is read: in a room of its own.
            K::Rt(RtOp::StrFit, _) => match (fit_of(e), self.text_parts(fit_of(e).1)) {
                ((Some(n), _), Some(parts)) => {
                    let room = self.new_local(Type::I64);
                    let bytes = rt(RtOp::BoardBuffer, vec![int(n, line)], Type::I64, line);
                    out.push(Stmt::Let(room, bytes));
                    let at = local(room, Type::I64, line);
                    let total = self.write_into(&parts, at.clone(), n, int(0, line), out, line);
                    out.push(too_long(&total, n));
                    vec![total, at]
                }
                _ => self.made_while_running(e),
            },
            K::Rt(RtOp::StrSliceRange, args) => self.slice(args, out),
            // A `Char` given to a text method, as text.
            K::Format(items) if items.len() == 1 && items[0].ty == Type::Char => {
                let parts = vec![PrintPart::Value(items[0].clone())];
                let room = self.new_local(Type::I64);
                let bytes = rt(RtOp::BoardBuffer, vec![int(4, line)], Type::I64, line);
                out.push(Stmt::Let(room, bytes));
                let at = local(room, Type::I64, line);
                let total = self.write_into(&parts, at.clone(), 4, int(0, line), out, line);
                vec![total, at]
            }
            K::Local(_)
            | K::Move(_)
            | K::GetField(..)
            | K::Index(..)
            | K::Call(..)
            | K::If(..)
            | K::Block(_)
            | K::Unwrap(_)
            | K::Panic(_)
            | K::Fail(_) => self.agg(e, out),
            _ => self.made_while_running(e),
        }
    }

    /// Copies what text variable `l` holds aside, into a room of `n`
    /// bytes: a text that reads it as `l` is written again.
    fn aside(&mut self, l: Local, leaves: &[Local], n: i64, out: &mut Vec<Stmt>) -> Expr {
        let line = self.line;
        let room = self.new_local(Type::I64);
        let bytes = rt(RtOp::BoardBuffer, vec![int(n, line)], Type::I64, line);
        out.push(Stmt::Let(room, bytes));
        let at = local(room, Type::I64, line);
        let len = local(leaves[0], Type::I64, line);
        self.copy_text(
            at.clone(),
            n,
            len.clone(),
            local(leaves[1], Type::I64, line),
            out,
        );
        let (len_was, at_was) = (self.new_local(Type::I64), self.new_local(Type::I64));
        out.push(Stmt::Let(len_was, len));
        out.push(Stmt::Let(at_was, at));
        let was = self.new_local(Type::I64);
        self.split.insert(was, vec![len_was, at_was]);
        let ty = self.was[&l];
        self.was.insert(was, ty);
        local(was, ty, line)
    }

    /// A problem at `e`'s line, and leaves of nothing.
    fn made_while_running(&mut self, e: &Expr) -> Vec<Expr> {
        let why = "text made while running outside a `String<max: n>` needs the heap; a board has none (spec 10.19)";
        self.problem(e.line, why);
        vec![int(0, e.line), int(0, e.line)]
    }
}

/// The limit a text is given to, and the text.
fn fit_of(e: &Expr) -> (Option<i64>, &Expr) {
    match &e.kind {
        K::Rt(RtOp::StrFit, args) => match args[1].kind {
            K::Int(n) => (Some(n as i64), &args[0]),
            _ => (None, e),
        },
        _ => (None, e),
    }
}

/// A panic when text of `len` bytes doesn't fit `String<max: n>`, in the
/// words of `kavach_runtime_core::text_too_long`.
fn too_long(len: &Expr, n: i64) -> Stmt {
    let line = len.line;
    let message = |bytes: &str| {
        let after = format!(" {bytes} doesn't fit String<max: {n}>");
        vec![text("text of ", line), len.clone(), text(&after, line)]
    };
    let one = cmp(BinOp::Eq, len.clone(), int(1, line));
    let which = Stmt::Expr(Expr {
        kind: K::If(
            Box::new(one),
            crate::Block {
                stmts: vec![panic(message("byte"), line)],
                value: None,
            },
            crate::Block {
                stmts: vec![panic(message("bytes"), line)],
                value: None,
            },
        ),
        ty: Type::Unit,
        line,
    });
    if_then(cmp(BinOp::Gt, len.clone(), int(n, line)), vec![which])
}
