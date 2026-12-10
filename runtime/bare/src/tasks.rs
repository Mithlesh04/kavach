// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tasks on a board (spec 10.19, decision 0222): one thread, each task
//! on one of the stacks the program sets aside (`[build] tasks` of
//! `[build] task_stack` bytes, the generated `kv_task_stacks`). A task
//! runs until it waits, for a task or a channel; then the task first in
//! line runs, and the one that waited goes to the back (spec 9.7). Every
//! task waiting with none able to go on is a deadlock, a panic (9.4).
//!
//! Slot 0 is `main`, on the board's own stack. The program's code knows
//! a task by its *handle*: its slot, and above it how many tasks that
//! slot had run before, so a slot used again is never the old task.

use crate::exports::panic_with;
use core::ptr::{addr_of, addr_of_mut};

/// The most tasks a program may have at once, besides `main`.
const MOST: usize = 16;

unsafe extern "C" {
    /// The program's task stacks, `kv_task_count` of `kv_task_stack_size`
    /// bytes, one after another (`compiler/backend/llvm/src/board_emit.rs`).
    static kv_task_stacks: u8;
    static kv_task_count: u32;
    static kv_task_stack_size: u32;
    /// The lowest address the running code's stack may reach (`func.rs`).
    static mut kv_tls_limit: i64;
    static _kv_stack_limit: u8;
    fn kv_bare_switch(save: *mut usize, to: usize);
    fn kv_bare_task_entry();
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Free,
    Running,
    Done,
}

#[derive(Clone, Copy)]
struct Slot {
    state: State,
    sp: usize,
    starter: usize,
    args: [i64; 16],
    result: [i64; 9],
    /// How many tasks this slot has run: the handle's high part.
    runs: i64,
    parent: usize,
    /// The spawn count when it started: `join` ends the ones after a mark.
    born: i64,
    cancelling: bool,
    waited: bool,
}

const EMPTY: Slot = Slot {
    state: State::Free,
    sp: 0,
    starter: 0,
    args: [0; 16],
    result: [0; 9],
    runs: 0,
    parent: 0,
    born: 0,
    cancelling: false,
    waited: false,
};

struct Tasks {
    slots: [Slot; MOST + 1],
    current: usize,
    /// The tasks waiting their turn, first in line first.
    line: [usize; MOST + 1],
    len: usize,
    spawned: i64,
    /// Turns given since anything changed: past every task's, a deadlock.
    idle: usize,
}

static mut TASKS: Tasks = Tasks {
    slots: [EMPTY; MOST + 1],
    current: 0,
    line: [0; MOST + 1],
    len: 0,
    spawned: 0,
    idle: 0,
};

/// The scheduler's state. There is one thread and no interrupt code runs
/// Kavach, so nothing else ever holds it.
fn tasks() -> &'static mut Tasks {
    // SAFETY: one thread, and each caller lets go before the next takes
    // it: a switch happens only between these calls, never inside one.
    unsafe { &mut *addr_of_mut!(TASKS) }
}

fn slot_of(handle: i64) -> usize {
    (handle & 0xff) as usize
}

/// Something changed: a task may go on.
fn moved() {
    tasks().idle = 0;
}

/// Gives the turn to the task first in line; the current one, unless it
/// ended, goes to the back.
fn switch(keep: bool) {
    let t = tasks();
    let me = t.current;
    if keep {
        t.line[t.len] = me;
        t.len += 1;
    }
    if t.len == 0 {
        panic_with("every task is waiting for another one (a deadlock)", 0);
    }
    let next = t.line[0];
    t.line.copy_within(1..t.len, 0);
    t.len -= 1;
    if next == me {
        return;
    }
    t.current = next;
    let limit = match next {
        // The linker script defines the symbol; only its address is used.
        0 => addr_of!(_kv_stack_limit) as i64,
        n => base(n) as i64 + 256,
    };
    let to = t.slots[next].sp;
    let save = addr_of_mut!(t.slots[me].sp);
    // SAFETY: the stack limit is the program's, set before each switch;
    // `to` is a stack `kv_bare_switch` saved, or one `spawn` laid out.
    unsafe {
        kv_tls_limit = limit;
        kv_bare_switch(save, to);
    }
}

/// The lowest address of slot `n`'s stack.
fn base(n: usize) -> usize {
    // SAFETY: the generated program defines these symbols.
    let (start, size) = unsafe {
        (
            addr_of!(kv_task_stacks) as usize,
            kv_task_stack_size as usize,
        )
    };
    start + (n - 1) * size
}

/// Waits: others run, and a deadlock is a panic.
fn pause() {
    let t = tasks();
    t.idle += 1;
    if t.idle > 2 * (t.len + 2) {
        panic_with("every task is waiting for another one (a deadlock)", 0);
    }
    switch(true);
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_spawn(starter: i64) -> i64 {
    // SAFETY: the generated program defines it.
    let count = unsafe { kv_task_count } as usize;
    let t = tasks();
    let free = (1..=count.min(MOST)).find(|&n| {
        let s = &t.slots[n];
        s.state == State::Free || (s.state == State::Done && s.waited)
    });
    let Some(n) = free else {
        let mut m = crate::show::Line::default();
        use core::fmt::Write;
        let _ = write!(m, "all {count} task stacks are in use: raise [build] tasks");
        panic_with(m.as_str(), 0)
    };
    // SAFETY: as in `base`.
    let size = unsafe { kv_task_stack_size } as usize;
    let top = (base(n) + size) & !7;
    // `kv_bare_switch` takes back r4 to r11, then the address to go on at.
    let frame = top - 9 * 4;
    let words = frame as *mut u32;
    for k in 0..9 {
        let v = match k {
            0 => n as u32,
            8 => kv_bare_task_entry as *const () as usize as u32,
            _ => 0,
        };
        // SAFETY: the frame is inside slot `n`'s own stack, which no task uses.
        unsafe { words.add(k).write(v) };
    }
    t.spawned += 1;
    let runs = t.slots[n].runs + 1;
    t.slots[n] = Slot {
        state: State::Running,
        sp: frame,
        starter: starter as usize,
        runs,
        parent: t.current,
        born: t.spawned,
        ..EMPTY
    };
    t.line[t.len] = n;
    t.len += 1;
    moved();
    (runs << 8) | n as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_set_arg(handle: i64, k: i64, v: i64) {
    tasks().slots[slot_of(handle)].args[k as usize] = v;
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_arg(k: i64) -> i64 {
    let t = tasks();
    t.slots[t.current].args[k as usize]
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_done(k: i64, v: i64) {
    let t = tasks();
    t.slots[t.current].result[k as usize] = v;
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_result(handle: i64, k: i64) -> i64 {
    tasks().slots[slot_of(handle)].result[k as usize]
}

/// Where a task starts: it runs its starter, which runs the spawned
/// code, then ends and gives the turn away for good.
#[unsafe(no_mangle)]
pub extern "C" fn kv_bare_task_main(n: usize) -> ! {
    let starter = tasks().slots[n].starter;
    // SAFETY: the compiler gave the address of a starter function, which
    // takes nothing and gives nothing (`kavach_kir::by_value`).
    let run: extern "C" fn() = unsafe { core::mem::transmute(starter) };
    run();
    tasks().slots[n].state = State::Done;
    moved();
    switch(false);
    panic_with("a task that ended ran again", 0)
}

/// Waits for the task `handle` to end.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_wait(handle: i64) {
    let n = slot_of(handle);
    while tasks().slots[n].state == State::Running {
        pause();
    }
    tasks().slots[n].waited = true;
    moved();
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_mark() -> i64 {
    tasks().spawned
}

/// Ends the tasks the running one started after `mark` (spec 9.2): each
/// is told to stop, and this waits for it at its next wait.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_join(mark: i64) {
    let me = tasks().current;
    loop {
        let t = tasks();
        let left = (1..=MOST).find(|&n| {
            let s = &t.slots[n];
            s.parent == me && s.born > mark && s.state == State::Running
        });
        let Some(n) = left else { break };
        t.slots[n].cancelling = true;
        pause();
    }
    let t = tasks();
    for n in 1..=MOST {
        let s = &mut t.slots[n];
        if s.parent == me && s.born > mark && s.state == State::Done {
            s.state = State::Free;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_board_cancelling() -> i64 {
    let t = tasks();
    t.slots[t.current].cancelling as i64
}

/// A channel's header (`kavach_kir::by_value`'s `tasks.rs`): items held,
/// the first one's place, room, and whether it is closed.
fn header(ch: i64) -> *mut i64 {
    ch as usize as *mut i64
}

fn field(ch: i64, k: usize) -> i64 {
    // SAFETY: the compiler passes a channel's header, four numbers in the
    // frame of the function that made it, which outlives every task using it.
    unsafe { header(ch).add(k).read() }
}

/// Waits until channel `ch` has room; putting into a closed one panics.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_wait_room(ch: i64, line: i64) {
    loop {
        if field(ch, 3) != 0 {
            panic_with("`put` into a closed channel", line as i32);
        }
        if field(ch, 0) < field(ch, 2) {
            moved();
            return;
        }
        pause();
    }
}

/// Waits until channel `ch` holds an item (1), or is closed and empty (0).
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_wait_item(ch: i64) -> i64 {
    loop {
        if field(ch, 0) > 0 {
            moved();
            return 1;
        }
        if field(ch, 3) != 0 {
            return 0;
        }
        pause();
    }
}

/// `try_put` on channel `ch`: 1 when it has room and is open; 0 when it
/// is full or closed, after the other tasks had a turn, so a loop that
/// tries again lets the takers run.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_try_room(ch: i64) -> i64 {
    if field(ch, 3) == 0 && field(ch, 0) < field(ch, 2) {
        moved();
        return 1;
    }
    switch(true);
    0
}

/// `try_take` on channel `ch`: 1 when it holds an item; 0 when it is
/// empty, after the other tasks had a turn.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_try_item(ch: i64) -> i64 {
    if field(ch, 0) > 0 {
        moved();
        return 1;
    }
    switch(true);
    0
}

core::arch::global_asm!(
    ".syntax unified",
    ".global kv_bare_switch",
    ".thumb_func",
    "kv_bare_switch:",
    "push {{r4-r11, lr}}",
    "mov r2, sp",
    "str r2, [r0]",
    "mov sp, r1",
    "pop {{r4-r11, pc}}",
    ".global kv_bare_task_entry",
    ".thumb_func",
    "kv_bare_task_entry:",
    "mov r0, r4",
    "bl kv_bare_task_main",
    "b .",
);
