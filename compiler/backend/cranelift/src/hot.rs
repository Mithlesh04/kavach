// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot --native` (spec 10.5, decision 0211): function
//! bodies changed while the program runs are compiled again and swapped
//! in, keeping its values. Each version of the program is a *generation*,
//! compiled into a JIT module of its own, which is never freed: code
//! still running in an old generation goes on as it was. A generation's
//! calls of program functions go through its own table of addresses
//! (`compile` with `hot`), and swapping in a new generation points every
//! table at the new code of each function it has too. A closure keeps the
//! code it was made with, as the interpreter's lambdas keep theirs.

use crate::{Entry, enter, jit, note_functions};
use cranelift_jit::JITModule;
use cranelift_module::{FuncOrDataId, Module};
use kavach_kir::{ExprKind, Program, RtOp, Shape, Type};
use kavach_runtime_native as runtime;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

/// The name of a generation's table of addresses in its code.
pub(crate) const TABLE: &str = "kv_hot_table";

/// A new version of the running program, and where to say whether it
/// was swapped in: `Ok`, or why it can't be, said after the files that
/// changed ("changed the kinds of values it makes"), so the program runs
/// again from its start.
pub struct Change {
    pub program: Program,
    pub answer: Sender<Result<(), String>>,
}

/// What finds a function again in another generation: its name, its
/// parameters, result and failing, whether it is a loop's chunk, and how
/// many before it had all of these.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    name: String,
    params: Vec<Type>,
    ret: Type,
    fails: bool,
    quiet: bool,
    nth: usize,
}

/// One generation: its module, which keeps its code, its table, and its
/// functions by key with their code.
struct Generation {
    _module: JITModule,
    table: &'static [AtomicUsize],
    /// Each function's key; none for one never swapped: a C function,
    /// or a closure's, whose closure an older generation may have made
    /// with other captures.
    keys: Vec<Option<Key>>,
    code: HashMap<Key, usize>,
}

/// Each function's key, as `Generation::keys` holds them.
fn keys(program: &Program) -> Vec<Option<Key>> {
    let closures = kavach_kir::borrows::closure_functions(&program.functions);
    let mut seen: HashMap<Key, usize> = HashMap::new();
    (program.functions.iter().enumerate())
        .map(|(i, f)| {
            if f.external.is_some() || closures[i] {
                return None;
            }
            let mut key = Key {
                name: f.name.clone(),
                params: f.params.iter().map(|p| f.locals[*p as usize]).collect(),
                ret: f.ret,
                fails: f.fails,
                quiet: i as u32 >= program.quiet_from,
                nth: 0,
            };
            let n = seen.entry(key.clone()).or_default();
            *n += 1;
            key.nth = *n;
            Some(key)
        })
        .collect()
}

impl Generation {
    /// `program` compiled, its table pointing at its own code; and its
    /// entry, and its calls.
    fn compile(
        program: &Program,
    ) -> Result<(Generation, cranelift_module::FuncId, crate::Calls), String> {
        let n = program.functions.len();
        let table: &'static [AtomicUsize] =
            Box::leak((0..n).map(|_| AtomicUsize::new(0)).collect());
        let (module, entry, calls) = jit(program, Some(table))?;
        let keys = keys(program);
        let mut code = HashMap::new();
        for (i, key) in keys.iter().enumerate() {
            let Some(FuncOrDataId::Func(id)) = module.get_name(&format!("kv_fn_{i}")) else {
                continue;
            };
            let at = module.get_finalized_function(id) as usize;
            table[i].store(at, Ordering::Release);
            if let Some(key) = key {
                code.insert(key.clone(), at);
            }
        }
        let generation = Generation {
            _module: module,
            table,
            keys,
            code,
        };
        Ok((generation, entry, calls))
    }
}

/// The running program's generations, and what each new one must keep.
struct Hot {
    gens: Vec<Generation>,
    /// The kinds of values, by number, as compiled code knows them.
    shapes: Vec<Shape>,
    /// The slot of each constant kept once per thread (`kavach_lower`'s
    /// `lower_consts.rs`), by its function's name and how many before it
    /// had the name.
    slots: HashMap<(String, usize), i128>,
    /// Whether the program started workers on every core (`Program::cores`).
    cores: bool,
}

/// The slot of each constant of `program` kept once per thread.
fn const_slots(program: &Program) -> HashMap<(String, usize), i128> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let mut out = HashMap::new();
    for f in program
        .functions
        .iter()
        .filter(|f| f.name.starts_with("const "))
    {
        let n = seen.entry(&f.name).or_default();
        *n += 1;
        let mut slot = None;
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::ConstHas, args) = &e.kind
                && let Some(ExprKind::Int(k)) = args.first().map(|a| &a.kind)
            {
                slot = Some(*k);
            }
            slot.is_some()
        });
        if let Some(slot) = slot {
            out.insert((f.name.clone(), *n), slot);
        }
    }
    out
}

impl Hot {
    /// Why `new` can't be swapped in: compiled code knows each kind of
    /// value by its number, and each kept constant by its slot, so a
    /// generation must keep both as they are. And only a program's start
    /// gives it a worker per core (spec 9.8).
    fn swappable(&self, new: &Program) -> Result<(), String> {
        if new.cores && !self.cores {
            return Err("spawns its first task on every core".into());
        }
        if new.shapes != self.shapes {
            return Err("changed the kinds of values it makes".into());
        }
        for (key, slot) in const_slots(new) {
            let moved = match self.slots.get(&key) {
                Some(was) => *was != slot,
                None => self.slots.values().any(|was| *was == slot),
            };
            if moved {
                let name = key.0.trim_start_matches("const ");
                return Err(format!("changed the constants it keeps (`{name}`)"));
            }
        }
        Ok(())
    }

    /// Compiles `new` and points every generation's calls at its code.
    fn swap(&mut self, new: &Program) -> Result<(), String> {
        self.swappable(new)?;
        let (newest, ..) = Generation::compile(new)?;
        for g in &self.gens {
            for (i, key) in g.keys.iter().enumerate() {
                if let Some(&at) = key.as_ref().and_then(|k| newest.code.get(k)) {
                    g.table[i].store(at, Ordering::Release);
                }
            }
        }
        self.slots.extend(const_slots(new));
        self.gens.push(newest);
        Ok(())
    }
}

/// Runs `program` with `args` as `run_with_args` does, swapping in each
/// change `changes` gives while it runs (`Change`). Its exit code.
pub fn run_hot(
    program: &Program,
    args: &[String],
    changes: Receiver<Change>,
) -> Result<i32, String> {
    runtime::rt_std::set_args(args.to_vec());
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(runtime::STACK_SIZE)
            .spawn_scoped(scope, || hot_here(program, changes))
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "native code crashed".to_string())?
    })
}

/// Compiles `program` here and runs it on a thread of its own, while
/// this one compiles the changes and swaps them in.
fn hot_here(program: &Program, changes: Receiver<Change>) -> Result<i32, String> {
    // Tasks on every core keep a stack limit per thread (`stack.rs`).
    if program.cores {
        runtime::rt::set_limit_slot(runtime::kv_thread_limit_slot);
    }
    runtime::start(&program.path, program.shapes.as_slice());
    let (first, entry, calls) = Generation::compile(program)?;
    note_functions(&first._module, program, calls);
    let entry = Entry::of(&first._module, entry, program);
    let mut hot = Hot {
        gens: vec![first],
        shapes: program.shapes.clone(),
        slots: const_slots(program),
        cores: program.cores,
    };
    let runner = std::thread::Builder::new()
        .stack_size(runtime::STACK_SIZE)
        .spawn(move || enter(entry))
        .map_err(|e| e.to_string())?;
    while !runner.is_finished() {
        match changes.recv_timeout(Duration::from_millis(50)) {
            Ok(mut change) => {
                // A panic's list names the calls in the first code only:
                // each line of this one is its own (`kavach_kir::inlined`).
                change.program.forget_inlined();
                // Tasks on other cores may run on after a change that took
                // out the last `spawn cores`: its code keeps a pool and
                // stack limit per thread, as theirs does.
                change.program.cores |= program.cores;
                let _ = change.answer.send(hot.swap(&change.program));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let code = runner.join().map_err(|_| "native code crashed".to_string());
    // Only now: the code stays while the program runs.
    drop(hot);
    code
}

#[cfg(test)]
mod tests;
