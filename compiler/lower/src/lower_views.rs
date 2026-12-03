// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text views and builders (spec 2.18). Both are text in native code: a
//! view's slices, `trim`s, `split` and `lines` give views of its string
//! (`runtime/native/src/rt_views.rs`), and a builder is a `String` that
//! `push` (`kv_concat`), `insert` and `remove` change in place while it
//! has one holder (spec 6.1). `replace` is a `remove`, then an `insert`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{Prim, Ty};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `s.view(…)`, `v.find(t)`, `v.to_string()` and a builder's methods,
    /// on `values` (the receiver first); `None` for any other call.
    pub(crate) fn view_method(
        &mut self,
        base: &ast::Expr,
        name: &str,
        values: &mut Vec<ir::Expr>,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let kind = match self.c.expr_types.get(&(base.span.start, base.span.end)) {
            Some(Ty::Prim(Prim::String)) => "String",
            Some(Ty::Builtin("StrView", _)) => "StrView",
            Some(Ty::Builtin("TextBuilder", _)) => "TextBuilder",
            _ => return Ok(None),
        };
        let text = self.str_type();
        let mut v = std::mem::take(values);
        let made = match (kind, name, v.len()) {
            (_, "view", 1) | ("TextBuilder", "to_string", 1) => v.pop(),
            ("StrView", "to_string", 1) => Some(self.at(K::Rt(RtOp::ViewOwn, v), ty, line)),
            ("StrView", "trim" | "trim_start" | "trim_end", 1) => {
                let which = ["trim", "trim_start", "trim_end"]
                    .iter()
                    .position(|n| *n == name);
                v.push(self.at(K::Int(which.unwrap_or(0) as i128), Type::I64, line));
                Some(self.at(K::Rt(RtOp::ViewTrim, v), ty, line))
            }
            ("StrView", "split", 2) => Some(self.at(K::Rt(RtOp::ViewSplit, v), ty, line)),
            ("StrView", "lines", 1) => Some(self.at(K::Rt(RtOp::ViewLines, v), ty, line)),
            ("StrView", "find", 2) => Some(ir::Expr {
                kind: K::Rt(RtOp::StrIndexOf, v),
                ty,
                line,
            }),
            ("TextBuilder", "push", 2) => {
                let part = v.pop().expect("a part");
                let b = v.pop().expect("the builder");
                Some(self.joined(b, part, line))
            }
            ("TextBuilder", "push_char", 2) => {
                let c = v.pop().expect("a character");
                let part = self.at(K::Format(vec![c]), text, line);
                let b = v.pop().expect("the builder");
                Some(self.joined(b, part, line))
            }
            ("TextBuilder", "insert" | "replace" | "remove" | "clear", _) => {
                Some(self.spliced(name, v, line))
            }
            _ => {
                *values = v;
                None
            }
        };
        Ok(made)
    }

    /// `a + b` on text: `a` grows in place when nothing else holds it.
    fn joined(&mut self, a: ir::Expr, b: ir::Expr, line: u32) -> ir::Expr {
        let text = self.str_type();
        self.at(K::Binary(BinOp::Add, Box::new(a), Box::new(b)), text, line)
    }

    /// `b.insert(at, t)`, `b.replace(start, end, t)`, `b.remove(start,
    /// end)`, `b.clear()`, changing the builder in place: a `replace` is
    /// a `remove`, then an `insert` at its start. A `start` after `end`
    /// panics (a contract).
    fn spliced(&mut self, name: &str, v: Vec<ir::Expr>, line: u32) -> ir::Expr {
        let text = self.str_type();
        let int = |n: i128| ir::Expr {
            kind: K::Int(n),
            ty: Type::I64,
            line,
        };
        let rt = |op, args| ir::Expr {
            kind: K::Rt(op, args),
            ty: text,
            line,
        };
        let mut v = v.into_iter();
        let mut next = |what: &str| v.next().unwrap_or_else(|| panic!("{what}"));
        let b = next("the builder");
        match name {
            "insert" => {
                let at = next("a position");
                return rt(RtOp::BuilderInsert, vec![b, at, next("a part")]);
            }
            "clear" => return rt(RtOp::BuilderRemove, vec![b, int(0), int(i64::MAX.into())]),
            _ => {}
        }
        let (start, end) = (next("a start"), next("an end"));
        let mut stmts = Vec::new();
        let mut hold = |e: ir::Expr, stmts: &mut Vec<Stmt>| {
            let l = self.new_local(e.ty);
            stmts.push(Stmt::Let(l, e));
            l
        };
        let (b, start, end) = (
            hold(b, &mut stmts),
            hold(start, &mut stmts),
            hold(end, &mut stmts),
        );
        let read = |s: &Self, l| s.local_expr(l, line);
        let cond = ir::Expr {
            kind: K::Binary(
                BinOp::Le,
                Box::new(read(self, start)),
                Box::new(read(self, end)),
            ),
            ty: Type::Bool,
            line,
        };
        stmts.push(Stmt::Check {
            cond,
            message: format!("contract failed: `{name}` starts after its end"),
            line,
        });
        let args = vec![read(self, b), read(self, start), read(self, end)];
        let mut value = rt(RtOp::BuilderRemove, args);
        if name == "replace" {
            value = rt(
                RtOp::BuilderInsert,
                vec![value, read(self, start), next("a part")],
            );
        }
        self.at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(value)),
            }),
            text,
            line,
        )
    }
}
