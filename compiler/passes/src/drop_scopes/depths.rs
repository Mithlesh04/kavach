// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a variable's value ends. The compiler may wrap a call that can
//! fail, or arguments worked out in order, in blocks of its own and read
//! the value after them (`Part(name: f(), from: open())` reads `from` after
//! the block that is `name`'s value), so the value ends with the innermost
//! block that holds every mention of it, past those wrappers.

use kavach_kir::ir::*;
use kavach_kir::walk::{Part, parts, stmt_parts};
use std::collections::{HashMap, HashSet};

/// Where the variables of a body that hold a value to end are mentioned.
pub(super) struct Found {
    /// For each, how deep the innermost block that holds every mention of
    /// it is: the function's body is 1, and so on, as `Pass` numbers its
    /// `scopes`.
    pub(super) depths: HashMap<Local, usize>,
    /// Those read once, outside the block that gave them their value. No
    /// variable of the program is: the compiler keeps an argument so until
    /// its call, which then takes the value over and lets go of it when it
    /// returns, as it does one worked out in its place.
    pub(super) handed_over: HashSet<Local>,
}

/// Looks through `body` for the variables that `holds` says to end.
pub(super) fn of(body: &mut Block, holds: &dyn Fn(Local) -> bool) -> Found {
    let mut found = Depths {
        path: Vec::new(),
        next: 0,
        common: HashMap::new(),
        lets: HashMap::new(),
        reads: HashMap::new(),
        holds,
    };
    found.block(body);
    let once = |l: &Local| found.reads.get(l) == Some(&1);
    let outside = |l: &Local| found.common[l].len() < found.lets[l];
    let handed_over = (found.lets.keys().copied())
        .filter(|l| once(l) && outside(l))
        .collect();
    let depths = (found.common.iter())
        .map(|(l, blocks)| (*l, blocks.len()))
        .collect();
    Found {
        depths,
        handed_over,
    }
}

/// Where each variable is mentioned: for each, the blocks around every
/// mention of it, outermost first (each block numbered as met), cut to
/// the ones all mentions share.
struct Depths<'h> {
    path: Vec<u32>,
    next: u32,
    common: HashMap<Local, Vec<u32>>,
    /// How deep the block of each `Let` is, and how often each is read.
    lets: HashMap<Local, usize>,
    reads: HashMap<Local, u32>,
    holds: &'h dyn Fn(Local) -> bool,
}

impl Depths<'_> {
    fn mention(&mut self, l: Local) {
        let Some(shared) = self.common.get_mut(&l) else {
            return;
        };
        let n = shared.iter().zip(&self.path).take_while(|(a, b)| a == b);
        shared.truncate(n.count());
    }

    /// Local `l` is given a value here, by a `Let` when `plain`.
    fn given(&mut self, l: Local, plain: bool) {
        if !(self.holds)(l) {
            return;
        }
        if self.common.contains_key(&l) {
            self.mention(l);
        } else {
            self.common.insert(l, self.path.clone());
            if plain {
                self.lets.insert(l, self.path.len());
            }
        }
    }

    /// Walks blocks as `Pass` does, so that depths match its `scopes`.
    fn block(&mut self, b: &mut Block) {
        self.next += 1;
        self.path.push(self.next);
        for s in &mut b.stmts {
            match s {
                Stmt::Let(value, _) => self.given(*value, true),
                // A call that can fail gives its error a local too (5.3).
                Stmt::LetResult { value, error, .. } => {
                    self.given(*value, false);
                    self.given(*error, false);
                }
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
            *self.reads.entry(l).or_default() += 1;
        }
        parts(e, &mut |p| self.part(p));
    }
}
