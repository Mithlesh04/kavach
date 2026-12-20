// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Leaving a function: its heap locals are released, then it returns, or
//! goes on unwinding (`unwind.rs`).
//!
//! Each return releases every local itself, so LLVM sees which of them
//! are still empty there and drops those releases. The unwind block reads
//! every local too, so LLVM keeps each local's value at every call that
//! may panic. Both are places times locals: a function of 66 returns and
//! 524 heap locals was 565,000 lines of IR, and a program of such functions
//! took LLVM five minutes. Such a function keeps its heap locals in memory,
//! side by side in `%held`, and one call releases them all.

use crate::func::FnEmit;
use crate::module::{llvm_type, ret_type};
use kavach_kir::walk::any_in_block;
use kavach_kir::{Function, Local, Type};

/// A function whose heap locals times its expressions are more than this
/// keeps them in memory. With 100,000, LLVM takes half as long again on a
/// large program; with every function's in memory, the benchmarks run at
/// most 7% slower, and nearly all their functions are below this.
const MOST_IN_REGISTERS: usize = 20_000;

/// Lets go of `%n` heap values at `%held`, the last first.
const RELEASE_HELD: &str =
    "define internal void @kv_release_held(ptr %held, i64 %n) noinline uwtable {
entry:
  br label %next
next:
  %left = phi i64 [ %n, %entry ], [ %i, %release ], [ %i, %one ]
  %done = icmp eq i64 %left, 0
  br i1 %done, label %end, label %one
one:
  %i = sub i64 %left, 1
  %at = getelementptr i64, ptr %held, i64 %i
  %v = load i64, ptr %at
  %empty = icmp eq i64 %v, 0
  br i1 %empty, label %next, label %release
release:
  call void @kv_release(i64 %v)
  br label %next
end:
  ret void
}";

/// Whether LLVM would take too long with `f`'s heap locals in registers.
pub(crate) fn keeps_in_memory(f: &Function) -> bool {
    let locals = f.locals.iter().filter(|t| t.is_ref()).count();
    let mut size = 0;
    any_in_block(&f.body, &mut |_| {
        size += 1;
        false
    });
    locals * size > MOST_IN_REGISTERS
}

impl FnEmit<'_> {
    /// Releases the heap locals, then returns `value` (or the zero of the
    /// return type after a panic). `main` frees its locals only when leaks
    /// are checked: the program ends right after it, and the system takes
    /// back all memory (as in the Cranelift backend).
    pub(crate) fn ret(&mut self, value: Option<String>) {
        self.leave(value, None);
    }

    /// Returns `value` and, from a function that can fail, `error` (an
    /// owned error, or 0 for none).
    pub(crate) fn leave(&mut self, value: Option<String>, error: Option<String>) {
        if self.is_main {
            let (free, done) = (self.label(), self.label());
            let flag = self.val("load i64, ptr @kv_free_at_exit".into());
            let set = self.val(format!("icmp ne i64 {flag}, 0"));
            self.cond_br(&set, &free, &done);
            self.start(&free);
            self.release_locals();
            self.br(&done);
            self.start(&done);
        } else if !self.quiet {
            // A quiet chunk (decision 0031) only borrows its captures:
            // releasing them here would race with the other chunks.
            self.release_locals();
        }
        let t = self.f.ret;
        let error = error.unwrap_or_else(|| "0".into());
        match (value.or_else(|| Self::zero(t)), self.f.fails) {
            (_, true) if t == Type::Unit => self.ins(format!("ret i64 {error}")),
            (Some(v), true) => {
                let ty = ret_type(t, true);
                let one = self.val(format!("insertvalue {ty} poison, {} {v}, 0", llvm_type(t)));
                let both = self.val(format!("insertvalue {ty} {one}, i64 {error}, 1"));
                self.ins(format!("ret {ty} {both}"));
            }
            (Some(v), false) if t != Type::Unit => self.ins(format!("ret {} {v}", llvm_type(t))),
            _ => self.ins("ret void".into()),
        }
        self.dead();
    }

    /// Whether local `l` holds its own reference to a heap value.
    pub(crate) fn holds(&self, l: Local) -> bool {
        self.f.locals[l as usize].is_ref() && !self.borrowed[l as usize]
    }

    /// The heap locals to release, the last made first, as a cancelled
    /// function returns from the middle of its blocks (spec 6.1).
    pub(crate) fn held(&self) -> Vec<Local> {
        let all = (0..self.f.locals.len() as Local).rev();
        all.filter(|l| self.holds(*l)).collect()
    }

    /// Releases every heap local.
    fn release_locals(&mut self) {
        if self.in_memory {
            return self.release_held("");
        }
        for l in self.held() {
            let v = self.load_local(l).expect("a heap value");
            self.release(&v);
        }
    }

    /// Releases the heap locals kept in memory, by a call with the operand
    /// bundle `bundle`.
    pub(crate) fn release_held(&mut self, bundle: &str) {
        self.m.declare("kv_release", "void", &["i64"], false);
        self.m.define("kv_release_held", RELEASE_HELD.into());
        self.write(&format!(
            "  call void @kv_release_held(ptr %held, i64 %held_n){bundle}"
        ));
    }
}

#[cfg(test)]
mod tests {
    /// The IR of `fn work`, with `n` lists, `n` returns and `n` calls that
    /// may panic.
    fn work(n: usize) -> String {
        let mut src = "fn work(k: Int) -> Int {\n".to_string();
        for i in 0..n {
            src += &format!("    let xs{i} = [k, {i}]\n    if xs{i}[k] == 0 {{ return {i} }}\n");
            src += &format!("    xs{i}.push(k)\n    print(xs{i}, k)\n");
        }
        src += "    k\n}\n\nfn main() {\n    print(work(1), work(2))\n}\n";
        let c = kavach_driver::compile(&src, "main.kav", Default::default());
        let program = kavach_lower::lower(&c).expect("lowers");
        let i = (program.functions.iter().position(|f| f.name == "work")).expect("work");
        let ir = crate::emit(&program);
        let at = ir.find(&format!("@kv_fn_{i}(")).expect("its code");
        let code = &ir[at..];
        code[..code.find("\n}\n").expect("its end")].to_string()
    }

    /// A function's code grows with its size, not with its returns times
    /// its heap locals: LLVM took minutes for a function of 500.
    #[test]
    fn many_heap_locals_are_released_by_one_call() {
        let small = work(4);
        assert!(!small.contains("%held"), "{small}");
        let (one, two) = (work(100), work(200));
        assert!(one.contains("call void @kv_release_held(ptr %held"));
        assert!(!one.contains("call void @kv_release(i64"));
        let (one, two) = (one.lines().count(), two.lines().count());
        assert!(two < one * 5 / 2, "{one} lines, then {two}");
    }
}
