// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The calls that led to a panic (spec 5.6, decision 0293), in native
//! code. The compiler writes one table into the program: for each
//! function, the place after each call in it and the program line of that
//! call, 8 bytes a call. Nothing reads it until a panic, which walks the
//! stack (`crash_stack.rs`) and looks each return address up. A call that
//! was inlined has no frame: its lines say so (`kavach_kir::inlined`),
//! and the table holds what each such line stands for.

use crate::crash_stack::{self, Seen};
use kavach_kir::inlined::FIRST;
use std::cell::Cell;
use std::sync::atomic::{AtomicPtr, Ordering};

/// How many of the calls are shown at each end, as the interpreter does
/// (`interp/src/panic_places.rs`).
const SHOWN: usize = 10;

/// The most calls looked at: running out of a native stack of 512 MB can
/// be 10 million calls deep, and looking at each takes about a
/// microsecond. Past these, the outermost calls are not known.
const DEEPEST: usize = 100_000;

/// The program's table (`table`).
static TABLE: AtomicPtr<u32> = AtomicPtr::new(std::ptr::null_mut());

/// The table of a program: `functions` has, for each one by number, its
/// calls as (the bytes from its start to the return address, the line);
/// `inlined` the line and the call of each inlined line. A call all in
/// the standard library (`in_std` of its lines), which no panic lists, is
/// left out. As 32-bit
/// words: how many functions and inlined lines there are, where each
/// function's calls start and the last ones end, then both lists.
pub fn table(
    mut functions: Vec<Vec<(u32, u32)>>,
    inlined: &[(u32, u32)],
    in_std: impl Fn(u32) -> bool,
) -> Vec<u32> {
    // Each inlined line comes after the line of its call.
    let listed = |line: u32, known: &[bool]| match line.checked_sub(FIRST) {
        Some(i) => known.get(i as usize).copied().unwrap_or(false),
        None => line != 0 && !in_std(line),
    };
    let mut known = Vec::with_capacity(inlined.len());
    for (line, call) in inlined {
        known.push(listed(*line, &known) || listed(*call, &known));
    }
    for f in &mut functions {
        f.retain(|(_, line)| listed(*line, &known));
    }
    let mut out = vec![functions.len() as u32, inlined.len() as u32];
    let mut at = 0;
    for f in &functions {
        out.push(at);
        at += f.len() as u32;
    }
    out.push(at);
    out.extend(inlined.iter().flat_map(|(line, call)| [*line, *call]));
    let mut calls: Vec<(u32, u32)> = Vec::new();
    for f in &functions {
        let from = calls.len();
        calls.extend(f);
        calls[from..].sort_unstable();
    }
    out.extend(calls.iter().flat_map(|(offset, line)| [*offset, *line]));
    out
}

/// Sets the running program's table, kept as long as the program runs.
pub fn set_table(words: &'static [u32]) {
    TABLE.store(words.as_ptr().cast_mut(), Ordering::Release);
}

/// `set_table` for generated code.
///
/// # Safety
/// `words` points to the compiler's `table`, which lives as long as the
/// program.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_set_call_places(words: *const u32) {
    TABLE.store(words.cast_mut(), Ordering::Release);
}

#[allow(unsafe_code)]
fn words() -> &'static [u32] {
    let at = TABLE.load(Ordering::Acquire);
    if at.is_null() {
        return &[];
    }
    // SAFETY: `at` is a whole table, kept as long as the program: its
    // first two words and the end of its functions' calls say how long it
    // is (`table`).
    unsafe {
        let (functions, lines) = (at.read() as usize, at.add(1).read() as usize);
        let calls = at.add(2 + functions).read() as usize;
        std::slice::from_raw_parts(at, 3 + functions + 2 * lines + 2 * calls)
    }
}

/// What inlined line `line` stands for: the line it was written on and
/// the line of its call. `None` for any other line.
fn inlined(line: u32) -> Option<(u32, u32)> {
    let i = line.checked_sub(FIRST)? as usize;
    let t = words();
    if i >= *t.get(1)? as usize {
        return None;
    }
    let at = 3 + t[0] as usize + 2 * i;
    Some((*t.get(at)?, *t.get(at + 1)?))
}

/// The line `line` of the program was written on, without the mark of a
/// panic about a secret.
pub(crate) fn written(line: i32) -> i32 {
    let line = line & !(kavach_kir::SECRET_LINE as i32);
    match inlined(line as u32) {
        Some((written, _)) => written as i32,
        None => line,
    }
}

/// The line of the call in function `function` that returns `offset`
/// bytes from its start; 0 when the table has none.
fn line_at(function: usize, offset: u32) -> u32 {
    let t = words();
    let (Some(&functions), Some(&lines)) = (t.first(), t.get(1)) else {
        return 0;
    };
    let (Some(&from), Some(&to)) = (t.get(2 + function), t.get(3 + function)) else {
        return 0;
    };
    if function >= functions as usize {
        return 0;
    }
    let calls = 3 + functions as usize + 2 * lines as usize;
    let pair = |i: usize| (t[calls + 2 * i], t[calls + 2 * i + 1]);
    let (mut low, mut high) = (from as usize, to as usize);
    while low < high {
        let middle = (low + high) / 2;
        match pair(middle).0.cmp(&offset) {
            std::cmp::Ordering::Equal => return pair(middle).1,
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }
    0
}

/// Where the calls of the code running now began: the stack pointer
/// there, and whether a panic's list goes on to the call that sent an
/// event (a handler's, not a task's). 0: the whole stack.
pub(crate) type Start = (usize, bool);

thread_local! {
    static START: Cell<Start> = const { Cell::new((0, false)) };
}

/// Puts `start` in place of where this thread's calls began.
pub(crate) fn swap_start(start: Start) -> Start {
    START.replace(start)
}

/// The calls made from now on by the function that holds local `here` are
/// the list's: `sent` when they are an event's handler's. Gives where they
/// began before, for `swap_start`.
pub(crate) fn start_at(here: &u8, sent: bool) -> Start {
    swap_start((std::ptr::from_ref(here) as usize, sent))
}

/// Calls `visit` with the line of each of the program's calls now running,
/// innermost first, the panic's own place the first of them. Whether it
/// was all of them (`DEEPEST`).
fn lines(visit: &mut dyn FnMut(u32)) -> bool {
    let (top, sent) = START.get();
    let mut left = DEEPEST;
    crash_stack::kavach_frames(&mut |seen| {
        let Seen {
            function,
            offset,
            sp,
        } = seen;
        // Past the start: only the line the event was sent from.
        let past = top != 0 && sp > top;
        if past && !sent {
            return false;
        }
        let mut line = line_at(function, offset);
        while line != 0 {
            let (own, call) = inlined(line).unwrap_or((line, 0));
            if !crate::rt::in_std(own as i32) {
                visit(own);
                left = left.saturating_sub(1);
                if past {
                    return false;
                }
            }
            line = call;
        }
        left > 0
    });
    left > 0
}

/// The line of the program's innermost call that runs now, or 0.
pub(crate) fn here() -> i32 {
    let mut first = 0;
    lines(&mut |line| {
        if first == 0 {
            first = line as i32;
        }
    });
    first
}

/// The lines a panic shown at `above` prints under its place: one
/// `  at <file>:<line>` for each call that led there, calls on one line
/// once, and of more than 20 only the 10 at each end.
pub(crate) fn shown(above: (&'static str, i32)) -> String {
    if words().is_empty() {
        return String::new();
    }
    let mut calls = Vec::new();
    let all = lines(&mut |line| calls.push(line));
    // The place itself is no call; a kernel's isn't on the stack.
    if (calls.first()).is_some_and(|l| crate::rt::location(*l as i32) == above) {
        calls.remove(0);
    }
    let left_out = match all {
        true => calls.len().saturating_sub(2 * SHOWN),
        false => calls.len().saturating_sub(SHOWN),
    };
    let mut above = above;
    let mut out = String::new();
    for (i, line) in calls.iter().enumerate() {
        if left_out > 0 && i == SHOWN {
            let over = if all { "" } else { "over " };
            out.push_str(&format!("\n  … {over}{left_out} more calls"));
        }
        if (SHOWN..SHOWN + left_out).contains(&i) {
            continue;
        }
        let at = crate::rt::location(*line as i32);
        if at != above {
            out.push_str(&format!("\n  at {}:{}", at.0, at.1));
            above = at;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each call is found by its function and where it returns to, and an
    /// inlined line gives the line it was written on and its call's.
    #[test]
    fn a_call_is_found_by_where_it_returns_to() {
        // Lines from 100 on are the library's.
        let functions = vec![
            vec![(40, 7), (12, 5), (30, 100)],
            vec![(9, FIRST + 2)],
            vec![(12, FIRST + 1)],
        ];
        let lines = [(3, 21), (102, FIRST), (100, 101)];
        let table = table(functions, &lines, |line| line >= 100);
        set_table(table.leak());
        assert_eq!(line_at(0, 12), 5);
        assert_eq!(line_at(0, 40), 7);
        assert_eq!(line_at(0, 13), 0);
        assert_eq!((line_at(0, 30), line_at(1, 9)), (0, 0));
        assert_eq!(line_at(1, 12), 0);
        assert_eq!(line_at(2, 12), FIRST + 1);
        assert_eq!(line_at(9, 12), 0);
        assert_eq!(inlined(FIRST + 1), Some((102, FIRST)));
        assert_eq!(inlined(FIRST), Some((3, 21)));
        assert_eq!(inlined(FIRST + 3), None);
        assert_eq!((written(FIRST as i32 + 1), written(9)), (102, 9));
        TABLE.store(std::ptr::null_mut(), Ordering::Release);
    }
}
