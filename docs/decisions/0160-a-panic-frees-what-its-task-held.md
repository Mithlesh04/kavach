# 0160. A panic frees what its task held

- **Status:** Accepted (a maintainer's choice, 2026-12-02)
- **Date:** 2026-12-02
- **Changes:** [decision 0065](0065-a-panic-stops-only-its-task.md) (what a panic leaves); spec 5.6, 6.1, 9.6; the interpreter, the LLVM backend, `runtime/native`

## Context

A panic in a spawned task or an agent's handler unwinds to the task's start, and `.wait()` gets it as an error ([decision 0065](0065-a-panic-stops-only-its-task.md)). Decision 0065 accepted that the values held in compiled frames leak, since generated code had no cleanup on the way out, and spec 6.1 said a panic runs no `drop`.

The memory checkers ([memcheck.md](../architecture/memcheck.md)) confirmed it: a server whose handler panics loses what the handler held at each panic, and the leak check (`KAVACH_CHECK_LEAKS`) had to skip every program where a task panicked.

A maintainer chose (2026-12-02): free it as the panic unwinds, as Rust does.

What each way of running a program needs:

- **The interpreter** already frees: a panic is a value (`Flow::Panic`) that returns through each call, and Rust frees the values as it goes. It only threw away the `drop`s they queued.
- **LLVM** has unwinding built in: a call can be an `invoke`, whose unwind edge runs cleanup code and goes on unwinding. Windows unwinds as C++ does (`__CxxFrameHandler3` with a `cleanuppad`), which a Rust panic already goes through; Linux and macOS as C's cleanups do (`__gcc_personality_v0` with a `landingpad … cleanup`).
- **Cranelift 0.125** has exception edges (`try_call`), but only for callees with the System V or `tail` calling convention, not Windows' `fastcall`, and an embedder must write the language-specific tables and the personality itself. On Windows there is no way at all.

## Decision

**A panic that stops a task or a handler frees what the calls it stops held, and runs their `drop`s before the task ends. The interpreter and LLVM-built code do it; Cranelift's code doesn't yet.**

1. **LLVM.** In every function but `main` and the quiet chunks of parallel loops (decision 0031) that has a heap local, every call that may unwind is an `invoke`. Its unwind edge goes to one block per function, which releases each heap local the function owns, the last made first, and goes on unwinding. Calls of intrinsics and of `kv_free`, which never panics, stay calls.
2. **A change in place empties the variable first.** `list[i] = v`, `p.x = v`, `list.push(v)` and the other operations that change a variable's value in place hand the variable's reference to the runtime. The runtime may let go of it before it panics: `list[i] = v` copies a shared list, letting go of the original, before it checks the index. So the variable holds nothing while the operation runs, and a panic inside one leaks that value instead of freeing it twice. In LLVM this costs nothing: the empty value is never stored once the variable is a register.
3. **Values on their way.** A variable's last read hands its value on (`moves.rs`), which used to empty the variable at once: then `xs[i]`, the most common panic, held its list only in a register when it panicked. In a function that unwinds, a last read that is only read from (`xs[i]`, `p.name`) keeps its variable until the value is let go of, and a last read given to a call keeps it until the call. A value made just for a read (`make()[i]`) or for a call's argument is released before a check's panic in that read (an index out of range, an overflow) or the stack check before that call.
4. **When `drop` runs.** Releasing a value of a `Drop` type queues its `drop`, as always (6.1). The queued `drop`s run where the panic is caught, at the task's or the handler's start, after the panic is printed and before the task ends: so the innermost call's values first, and in each call the last made first. `.wait()` gives the error after them.
5. **A `drop` that panics while they run ends the program**, with exit code 101 and both panics printed, as Rust aborts on a panic during unwinding. The program's state can't be trusted after cleanup itself failed, and it is the smallest rule: no second unwinding to define.
6. **A panic in the main task** ends the program at once (5.8), as before: nothing is freed or dropped.
7. **The leak check.** An LLVM build's `main` sets a flag (`kv_frees_on_panic`), and the leak check then counts what a panicking task left, as it counts everything else.

## Left out on purpose

- **Cranelift** (`kavach run --native`, and `kavach build` without LLVM's tools) frees nothing on a panic and runs no `drop`, as before: the cost of doing it without exception edges (a copy of every heap variable kept in memory, and a stack walker in the runtime) is not worth it for the development backend. Revisit when Cranelift has exception edges on Windows. Its runs skip the leak check after a panic, as before.
- **Other values in flight:** a value worked out for an argument when a later argument's call panics (`f(make(), g())` with `g` panicking), a collection a panic stops in the middle of changing (point 2), and the value it was given. Freeing them needs a cleanup for each call site, as Rust's has, instead of one per function.
- **No other way to catch a panic** is added: code still can't catch one (5.6).

## Consequences

- A server whose handlers panic keeps a flat memory: 10,000 panicking tasks in a row keep the same peak (`09-concurrency/a-panicking-task-frees-what-it-held.kav`).
- A program that never panics runs the same instructions: an `invoke` costs nothing until it unwinds.
- Code size: SIZES
- Spec 6.1's "a panic runs no `drop`" is gone: guards that give back a slot or close a file now do so when their task panics.
- `run --native` and LLVM builds differ after a panic in a task: the drops of what the task held run only in LLVM builds and the interpreter. The native cross-check (`tools/cli/tests/native.rs`) leaves the `run --native` run out for the tests of this rule.

## Alternatives considered

- **A copy of every heap variable in memory, found by a stack walker** at a panic: what Cranelift would need. One store per assignment in every function with heap variables, and the walker in the runtime. Rejected for now (above).
- **A per-task list of live values** that the panic releases: a push and a pop for every value made, in programs that never panic. Rejected: it slows every program down.
- **Abort on a panic during unwinding** versus **go on with the other drops:** going on would need a second kind of unwinding; ending the program is what Rust and C++ do.
