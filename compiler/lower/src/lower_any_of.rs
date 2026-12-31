// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Several patterns in one `match` arm, `1 | 2 => …` (spec 4.3): the arm
//! runs when any of them matches, and each name takes its part from the
//! first pattern that does.

use crate::lower::{Lowered, Lowerer};
use crate::lower_errors::Outcome;
use crate::lower_match::{Binds, Step};
use kavach_ast::{self as ast, PatternKind};
use kavach_kir::ir::{Block, Expr, ExprKind as K, Local, Type};

impl<'a> Lowerer<'a> {
    /// One pattern of an arm, on the value `of` a local and its type, or
    /// on the `outcome` of a call that can fail.
    pub(crate) fn arm_pattern(
        &mut self,
        p: &'a ast::Pattern,
        of: (Local, Type),
        outcome: &Option<(Outcome, Local)>,
        conds: &mut Vec<Expr>,
        binds: &mut Binds,
        line: u32,
    ) -> Lowered<()> {
        let (tmp, ty) = of;
        match (&p.kind, outcome) {
            (PatternKind::Ok(inner), Some((o, _))) => {
                conds.push(self.succeeded(o.error, line));
                self.pattern(inner, tmp, &mut Vec::new(), ty, conds, binds)
            }
            (PatternKind::Err(inner), Some((o, error))) => {
                conds.push(self.failed(o.error, line));
                // A plain number is read out of its box.
                let path = &mut Vec::from_iter(o.plain.map(|t| (Step::Unwrap, t)));
                let own = o.plain.unwrap_or(o.err);
                self.pattern(inner, *error, path, own, conds, binds)
            }
            _ => self.pattern(p, tmp, &mut Vec::new(), ty, conds, binds),
        }
    }

    /// Adds the condition of patterns `each`, given with their own
    /// conditions and names, and what the arm's names take. Every pattern
    /// binds the same names of the same types, each in a local of its own;
    /// the body reads the last one's.
    pub(crate) fn any_of(
        &mut self,
        each: Vec<(Vec<Expr>, Binds)>,
        conds: &mut Vec<Expr>,
        binds: &mut Binds,
        line: u32,
    ) {
        let yes = |e: bool| Expr {
            kind: K::Bool(e),
            ty: Type::Bool,
            line,
        };
        let join = |all: Vec<Expr>, and: bool| {
            let two = |a: Expr, b: Expr| Expr {
                kind: match and {
                    true => K::And(Box::new(a), Box::new(b)),
                    false => K::Or(Box::new(a), Box::new(b)),
                },
                ty: Type::Bool,
                line,
            };
            all.into_iter().reduce(two)
        };
        let mut tests = Vec::with_capacity(each.len());
        let mut parts: Vec<Binds> = Vec::with_capacity(each.len());
        for (conds, binds) in each {
            tests.push(join(conds, true).unwrap_or_else(|| yes(true)));
            parts.push(binds);
        }
        let last = parts.pop().unwrap_or_default();
        let name = |of: Local| {
            let known = self.local_names.iter().find(|(l, ..)| *l == of);
            known.map(|(_, name, _)| name.as_str())
        };
        for (local, mut value) in last {
            // From the last pattern back: the first that matches wins.
            for (test, part) in tests.iter().zip(&parts).rev() {
                let own = (part.iter())
                    .find(|(l, _)| name(*l) == name(local))
                    .map(|(_, e)| e.clone());
                let Some(own) = own else { continue };
                let ty = value.ty;
                let then = Block {
                    stmts: Vec::new(),
                    value: Some(Box::new(own)),
                };
                let otherwise = Block {
                    stmts: Vec::new(),
                    value: Some(Box::new(value)),
                };
                value = Expr {
                    kind: K::If(Box::new(test.clone()), then, otherwise),
                    ty,
                    line,
                };
            }
            binds.push((local, value));
        }
        // The body reads only the last pattern's locals.
        let unread: Vec<Local> = parts.iter().flatten().map(|(l, _)| *l).collect();
        self.local_names.retain(|(l, ..)| !unread.contains(l));
        conds.extend(join(tests, false));
    }
}
