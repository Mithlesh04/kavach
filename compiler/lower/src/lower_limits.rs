// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's `limit` rules in a guarded call in native code (spec 8.3):
//! what `sum(…)`, `count`, `held`, `tokens` and `cost` read, and the loop
//! that checks the rules until the runtime lets the call start or refuses
//! it (`runtime/native/src/rt_agents.rs`, `rt_under_way.rs`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_agents::{expr, int, not, rt, when};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Stmt, Type};
use kavach_resolver::DefKind;

impl<'a> Lowerer<'a> {
    /// Whether call `check` runs: its `limits`, once its `approvals`, then
    /// the runtime decides, into `refused`. When another call started
    /// meanwhile, the limits are checked again (decision 0313).
    pub(crate) fn decided(
        &mut self,
        check: ir::Local,
        refused: ir::Local,
        limits: Vec<Stmt>,
        approvals: Vec<Stmt>,
        line: u32,
    ) -> Vec<Stmt> {
        let (again, first) = (self.new_local(Type::Bool), self.new_local(Type::Bool));
        let verdict = self.new_local(Type::I64);
        let yes = |b| expr(K::Bool(b), Type::Bool, line);
        let set = |l, v: ir::Expr| Stmt::Expr(expr(K::Assign(l, Box::new(v)), Type::Unit, line));
        let is = |this: &Self, n: usize| {
            let v = this.local_expr(verdict, line);
            let eq = K::Binary(BinOp::Eq, Box::new(v), Box::new(int(n, line)));
            expr(eq, Type::Bool, line)
        };
        let asked = vec![self.local_expr(check, line)];
        let decide = vec![
            set(verdict, rt(RtOp::AgentDecide, asked, Type::I64, line)),
            set(refused, is(self, 1)),
            set(again, is(self, 2)),
        ];
        let mut body = vec![set(again, yes(false))];
        body.extend(limits);
        body.push(when(self.local_expr(first, line), approvals, line));
        body.push(set(first, yes(false)));
        body.push(when(not(self.local_expr(refused, line)), decide, line));
        vec![
            Stmt::Let(again, yes(true)),
            Stmt::Let(first, yes(true)),
            Stmt::Let(verdict, int(0, line)),
            Stmt::While {
                cond: self.local_expr(again, line),
                body: Block {
                    stmts: body,
                    value: None,
                },
            },
        ]
    }

    /// Binds the parameters a rule names (as the resolver defined them) to
    /// the locals of the method's parameters with the same names.
    pub(crate) fn bind_rule_params(&mut self, e: &ast::Expr, named: &[(String, ir::Local)]) {
        let res = &self.c.resolution;
        for (&start, &def) in &res.uses {
            let d = &res.defs[def];
            let inside = e.span.start <= start && start < e.span.end;
            if inside
                && d.kind == DefKind::Param
                && d.span.is_none()
                && let Some((_, l)) = named.iter().find(|(n, _)| *n == d.name)
            {
                self.local_ids.insert(def, *l);
            }
        }
    }

    /// `sum(x)` in a limit rule: the window's total with `x` added.
    pub(crate) fn rule_sum(
        &mut self,
        arg: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let Some((check, rule)) = self.agents.rule else {
            return Ok(None);
        };
        let x = self.expr(arg)?;
        let args = vec![self.local_expr(check, line), int(rule, line), x];
        Ok(Some(rt(RtOp::AgentSum, args, ty, line)))
    }

    /// `count` in a limit rule: the window's calls, this one too.
    pub(crate) fn rule_count(&self, line: u32) -> Option<ir::Expr> {
        let (check, rule) = self.agents.rule?;
        let args = vec![self.local_expr(check, line), int(rule, line)];
        Some(rt(RtOp::AgentCount, args, Type::I64, line))
    }

    /// `held` in a `limit` rule: the calls under way, this one too.
    pub(crate) fn rule_held(&self, line: u32) -> Option<ir::Expr> {
        let (check, rule) = self.agents.rule?;
        let args = vec![self.local_expr(check, line), int(rule, line)];
        Some(rt(RtOp::AgentHeld, args, Type::I64, line))
    }

    /// `tokens` in a `limit Ai` rule: what the window's earlier asks took.
    pub(crate) fn rule_tokens(&self, line: u32) -> Option<ir::Expr> {
        let (check, rule) = self.agents.rule?;
        let args = vec![self.local_expr(check, line), int(rule, line)];
        Some(rt(RtOp::AgentTokens, args, Type::I64, line))
    }

    /// `cost` in a `limit Ai` rule: what the window's earlier asks cost,
    /// a `Decimal` of type `ty` (spec 8.3).
    pub(crate) fn rule_cost(&self, ty: Type, line: u32) -> Option<ir::Expr> {
        let (check, rule) = self.agents.rule?;
        let args = vec![self.local_expr(check, line), int(rule, line)];
        Some(rt(RtOp::AgentCost, args, ty, line))
    }

    /// A rule's verdict (`report`: the check, the rule, its value), while
    /// no earlier rule refused: 0 passes, 1 refuses (into `refused`), 2
    /// waited for the `ask`s under way, so the rule is checked again
    /// (spec 8.3).
    pub(crate) fn rule_checked(
        &mut self,
        refused: ir::Local,
        report: Vec<ir::Expr>,
        line: u32,
    ) -> Vec<Stmt> {
        let again = self.new_local(Type::Bool);
        let verdict = self.new_local(Type::I64);
        let assign = |l, v: ir::Expr| Stmt::Expr(expr(K::Assign(l, Box::new(v)), Type::Unit, line));
        let is = |this: &Self, n: usize| {
            let v = this.local_expr(verdict, line);
            let eq = K::Binary(BinOp::Eq, Box::new(v), Box::new(int(n, line)));
            expr(eq, Type::Bool, line)
        };
        let checked = vec![
            assign(verdict, rt(RtOp::AgentLimit, report, Type::I64, line)),
            assign(refused, is(self, 1)),
            assign(again, is(self, 2)),
        ];
        let body = vec![
            assign(again, expr(K::Bool(false), Type::Bool, line)),
            when(not(self.local_expr(refused, line)), checked, line),
        ];
        vec![
            Stmt::Let(again, expr(K::Bool(true), Type::Bool, line)),
            Stmt::Let(verdict, int(0, line)),
            Stmt::While {
                cond: self.local_expr(again, line),
                body: Block {
                    stmts: body,
                    value: None,
                },
            },
        ]
    }
}
