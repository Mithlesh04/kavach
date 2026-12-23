// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The lines of inlined code. A panic lists the calls that led to it
//! (spec 5.6, decision 0293), and an inlined call has no frame on the
//! stack to find. So code copied from a function into its caller gets
//! lines of its own, from `FIRST` on: each stands for the line the code
//! was written on and the line of the call it was copied for, which may
//! be such a line too. `Program::inlined` says what each stands for, and
//! every reader of a line asks `Program::written` (the native runtime
//! does as it shows one).
//!
//! The table is made per thread while a program is lowered: `begin`
//! empties it and `finish` gives it, with only the lines left in the
//! program.

use crate::SECRET_LINE;
use crate::ir::{Block, Expr, ExprKind, Function, Program, Stmt};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// The first line that stands for inlined code: no program is this long.
/// Below `SECRET_LINE`, the mark any of these lines may have too, which
/// stays on the line itself and is not in the table.
pub const FIRST: u32 = 1 << 29;

/// What one such line stands for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Inlined {
    /// The line the code was written on.
    pub line: u32,
    /// The line of the call it was copied for, maybe an inlined one too.
    pub call: u32,
    /// The function it was copied from.
    pub of: Arc<str>,
}

#[derive(Default)]
struct Table {
    lines: Vec<Inlined>,
    numbers: HashMap<Inlined, u32>,
    /// The first line of the standard library.
    std_from: u32,
}

thread_local! {
    static TABLE: RefCell<Table> = RefCell::default();
}

/// Starts a program whose standard library begins at line `std_from`.
pub fn begin(std_from: u32) {
    TABLE.with_borrow_mut(|t| {
        *t = Table {
            std_from,
            ..Table::default()
        }
    });
}

/// The line inlined line `line` was written on; any other line as it is.
/// Neither has the mark of a panic about a secret.
pub fn written(line: u32) -> u32 {
    let line = line & !SECRET_LINE;
    match line.checked_sub(FIRST) {
        Some(i) => TABLE.with_borrow(|t| t.lines.get(i as usize).map_or(line, |l| l.line)),
        None => line,
    }
}

/// The lines of `block`, copied from function `of` for the call at line
/// `call`, now say so. Not for a call in the standard library, which no
/// panic lists.
pub fn copied(block: &mut Block, of: &str, call: u32) {
    note(block, of, call, false);
}

/// `body`, the body of a lambda written where it is used, is run for the
/// call at line `call`. Code on that same line shows nothing more: calls
/// in a row on one line are shown once.
pub fn lambda(body: &mut Expr, call: u32) {
    let mut block = Block::default();
    let empty = Expr {
        kind: ExprKind::None,
        ..*body
    };
    block.value = Some(Box::new(std::mem::replace(body, empty)));
    note(&mut block, "lambda", call, true);
    if let Some(e) = block.value {
        *body = *e;
    }
}

fn note(block: &mut Block, of: &str, call: u32, once: bool) {
    let call = call & !SECRET_LINE;
    TABLE.with_borrow_mut(|t| {
        // Nor for one the compiler made, which has no line.
        if call == 0 || (t.std_from != 0 && t.line(call) >= t.std_from) {
            return;
        }
        let of: Arc<str> = of.into();
        let mut known = HashMap::new();
        lines_mut(block, &mut |l| {
            let (line, secret) = (*l & !SECRET_LINE, *l & SECRET_LINE);
            if line != 0 && !(once && line == call) {
                *l = t.called(line, call, &of, &mut known) | secret;
            }
        });
    });
}

impl Table {
    fn line(&self, line: u32) -> u32 {
        match line.checked_sub(FIRST) {
            Some(i) => self.lines.get(i as usize).map_or(line, |l| l.line),
            None => line,
        }
    }

    /// `line`, whose outermost call was made from `call` in `of`.
    fn called(
        &mut self,
        line: u32,
        call: u32,
        of: &Arc<str>,
        known: &mut HashMap<u32, u32>,
    ) -> u32 {
        if let Some(n) = known.get(&line) {
            return *n;
        }
        let inner = line
            .checked_sub(FIRST)
            .and_then(|i| self.lines.get(i as usize))
            .cloned();
        let entry = match inner {
            Some(i) => Inlined {
                call: self.called(i.call, call, of, known),
                ..i
            },
            None => Inlined {
                line,
                call,
                of: of.clone(),
            },
        };
        let next = FIRST + self.lines.len() as u32;
        let n = *self.numbers.entry(entry.clone()).or_insert(next);
        if n == next {
            self.lines.push(entry);
        }
        known.insert(line, n);
        n
    }
}

/// Ends the program made of `functions`: the table, with only the lines
/// they still use, which are numbered anew.
pub fn finish(functions: &mut [Function]) -> Vec<Inlined> {
    let all = TABLE.with_borrow_mut(std::mem::take).lines;
    let mut numbers = vec![None; all.len()];
    let mut kept = Vec::new();
    for f in functions {
        lines_mut(&mut f.body, &mut |l| {
            let (line, secret) = (*l & !SECRET_LINE, *l & SECRET_LINE);
            *l = keep(line, &all, &mut numbers, &mut kept) | secret;
        });
    }
    kept
}

fn keep(line: u32, all: &[Inlined], numbers: &mut [Option<u32>], kept: &mut Vec<Inlined>) -> u32 {
    let Some(i) = line.checked_sub(FIRST).map(|i| i as usize) else {
        return line;
    };
    let Some(entry) = all.get(i) else {
        return line;
    };
    if let Some(n) = numbers[i] {
        return n;
    }
    let call = keep(entry.call, all, numbers, kept);
    kept.push(Inlined {
        call,
        ..entry.clone()
    });
    let n = FIRST + (kept.len() - 1) as u32;
    numbers[i] = Some(n);
    n
}

/// Calls `f` on every line in `block`, at any depth.
fn lines_mut(block: &mut Block, f: &mut impl FnMut(&mut u32)) {
    crate::walk::exprs_mut(block, &mut |e| f(&mut e.line));
    crate::walk::blocks_mut(block, &mut |b| {
        for s in &mut b.stmts {
            if let Stmt::Check { line, .. } = s {
                f(line);
            }
        }
    });
}

impl Program {
    /// The line `line` was written on (`inlined`), without the mark of a
    /// panic about a secret.
    pub fn written(&self, line: u32) -> u32 {
        let line = line & !SECRET_LINE;
        match line.checked_sub(FIRST) {
            Some(i) => self.inlined.get(i as usize).map_or(line, |l| l.line),
            None => line,
        }
    }

    /// Puts the line it was written on in place of each inlined line, for
    /// a build that lists no calls.
    pub fn forget_inlined(&mut self) {
        let table = std::mem::take(&mut self.inlined);
        for f in &mut self.functions {
            lines_mut(&mut f.body, &mut |l| {
                let (line, secret) = (*l & !SECRET_LINE, *l & SECRET_LINE);
                if let Some(i) = line.checked_sub(FIRST) {
                    *l = table.get(i as usize).map_or(line, |t| t.line) | secret;
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Type;

    fn at(line: u32) -> Expr {
        Expr {
            kind: ExprKind::Int(0),
            ty: Type::I64,
            line,
        }
    }

    fn block(lines: &[u32]) -> Block {
        Block {
            stmts: lines.iter().map(|l| Stmt::Expr(at(*l))).collect(),
            value: None,
        }
    }

    fn lines(b: &mut Block) -> Vec<u32> {
        let mut out = Vec::new();
        lines_mut(b, &mut |l| out.push(*l));
        out
    }

    /// A line marked as being about a secret stays marked, and the table
    /// holds it without the mark.
    #[test]
    fn a_secret_lines_mark_stays_on_the_line() {
        begin(1000);
        let mut b = block(&[3 | SECRET_LINE]);
        copied(&mut b, "c", 12 | SECRET_LINE);
        let l = lines(&mut b)[0];
        assert_eq!((l & SECRET_LINE, written(l)), (SECRET_LINE, 3));
        TABLE.with_borrow(|t| assert_eq!((t.lines[0].line, t.lines[0].call), (3, 12)));
    }

    /// `c`'s line 3 copied into `b` at 12, then into `a` at 20: written on
    /// 3, called from 12, called from 20. `b`'s own line 11: from 20.
    #[test]
    fn a_copy_of_a_copy_keeps_every_call() {
        begin(1000);
        let mut b = block(&[3, 3]);
        copied(&mut b, "c", 12);
        b.stmts.push(Stmt::Expr(at(11)));
        copied(&mut b, "b", 20);
        assert_eq!(
            lines(&mut b)
                .iter()
                .map(|l| written(*l))
                .collect::<Vec<_>>(),
            [3, 3, 11]
        );
        // A call in the standard library adds nothing.
        copied(&mut b, "s", 1001);
        let mut f = [Function {
            name: "a".into(),
            params: vec![],
            ret: Type::Unit,
            locals: vec![],
            names: Vec::new(),
            body: b,
            line: 19,
            fails: false,
            external: None,
            variadic: false,
        }];
        let table = finish(&mut f);
        let chain = |mut line: u32| {
            let mut out = Vec::new();
            while let Some(i) = line.checked_sub(FIRST) {
                out.push(table[i as usize].line);
                line = table[i as usize].call;
            }
            out.push(line);
            out
        };
        let left = lines(&mut f[0].body);
        assert_eq!(left[0], left[1], "the same line is one entry");
        assert_eq!(chain(left[0]), [3, 12, 20]);
        assert_eq!(chain(left[2]), [11, 20]);
        assert_eq!(
            table.len(),
            3,
            "the lines no longer used are gone: {table:?}"
        );
    }
}
