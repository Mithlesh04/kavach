// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where the value a call that can fail gave (a `LetResult`'s) ends. The
//! compiler may wrap the call in blocks of its own and read the value
//! after them, so the value ends with the innermost block that holds
//! every mention of it, past those wrappers.

use kavach_kir::ir::*;
use kavach_kir::walk::{Part, parts, stmt_parts};
use std::collections::HashMap;

/// For each value a call that can fail in `body` gave, how deep the
/// innermost block that holds every mention of it is: the function's
/// body is 1, and so on, as `Pass` numbers its `scopes`.
pub(super) fn of(body: &mut Block) -> HashMap<Local, usize> {
    let mut found = Depths::default();
    found.block(body);
    (found.common.into_iter())
        .map(|(l, blocks)| (l, blocks.len()))
        .collect()
}

/// Where each value a call that can fail gave is mentioned: for each,
/// the blocks around every mention of it, outermost first (each block
/// numbered as met), cut to the ones all mentions share.
#[derive(Default)]
struct Depths {
    path: Vec<u32>,
    next: u32,
    common: HashMap<Local, Vec<u32>>,
}

impl Depths {
    fn mention(&mut self, l: Local) {
        let Some(shared) = self.common.get_mut(&l) else {
            return;
        };
        let n = shared.iter().zip(&self.path).take_while(|(a, b)| a == b);
        shared.truncate(n.count());
    }

    /// Walks blocks as `Pass` does, so that depths match its `scopes`.
    fn block(&mut self, b: &mut Block) {
        self.next += 1;
        self.path.push(self.next);
        for s in &mut b.stmts {
            match s {
                Stmt::LetResult { value, .. } if !self.common.contains_key(value) => {
                    self.common.insert(*value, self.path.clone());
                }
                Stmt::LetResult { value, .. } => self.mention(*value),
                Stmt::ForEach { list, .. } => self.mention(*list),
                _ => {}
            }
            stmt_parts(s, &mut |p| self.part(p));
        }
        if let Some(v) = &mut b.value {
            self.expr(v);
        }
        self.path.pop();
    }

    fn part(&mut self, p: Part<'_>) {
        match p {
            Part::Expr(x) => self.expr(x),
            Part::Block(b) => self.block(b),
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Local(l) | ExprKind::Move(l) | ExprKind::Assign(l, _) = e.kind {
            self.mention(l);
        }
        parts(e, &mut |p| self.part(p));
    }
}
