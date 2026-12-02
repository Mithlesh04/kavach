// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The order inlining visits functions in: callees before their callers
//! (the call graph's strongly connected components, as Tarjan finds
//! them), so a callee's body is copied with its own calls already
//! inlined, and `a → b → c` flattens in one pass.

use kavach_kir::ir::*;
use kavach_kir::walk::any_in_block;

/// The functions called directly by each function.
fn callees(functions: &[Function]) -> Vec<Vec<usize>> {
    (functions.iter())
        .map(|f| {
            let mut out = Vec::new();
            any_in_block(&f.body, &mut |e| {
                if let ExprKind::Call(c, _) = e.kind {
                    out.push(c as usize);
                }
                false
            });
            out.sort_unstable();
            out.dedup();
            out
        })
        .collect()
}

/// Every function, callees first, and whether each is part of a cycle of
/// calls (a recursion, direct or through others).
pub(super) fn callees_first(functions: &[Function]) -> (Vec<usize>, Vec<bool>) {
    let edges = callees(functions);
    let n = functions.len();
    let unseen = usize::MAX;
    let (mut index, mut low) = (vec![unseen; n], vec![0; n]);
    let (mut on_stack, mut cyclic) = (vec![false; n], vec![false; n]);
    let (mut stack, mut order, mut next) = (Vec::new(), Vec::new(), 0);
    for root in 0..n {
        if index[root] != unseen {
            continue;
        }
        // Each entry: a function and how many of its callees were seen.
        let mut work = vec![(root, 0)];
        (index[root], low[root], next) = (next, next, next + 1);
        stack.push(root);
        on_stack[root] = true;
        while let Some(&mut (v, ref mut seen)) = work.last_mut() {
            if let Some(&w) = edges[v].get(*seen) {
                *seen += 1;
                if index[w] == unseen {
                    (index[w], low[w], next) = (next, next, next + 1);
                    stack.push(w);
                    on_stack[w] = true;
                    work.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(u, _)) = work.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                let mut part = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    part.push(w);
                    if w == v {
                        break;
                    }
                }
                let cycle = part.len() > 1 || edges[v].contains(&v);
                for &w in &part {
                    cyclic[w] = cycle;
                }
                order.extend(part);
            }
        }
    }
    (order, cyclic)
}

/// Whether each function is named in exactly one place in the program: one
/// direct call, and never used as a value.
pub(super) fn called_once(functions: &[Function]) -> Vec<bool> {
    let mut named = vec![0usize; functions.len()];
    for f in functions {
        any_in_block(&f.body, &mut |e| {
            if let ExprKind::Call(c, _) | ExprKind::Closure { func: c, .. } = e.kind {
                named[c as usize] += 1;
            }
            false
        });
    }
    named.iter().map(|&n| n == 1).collect()
}
