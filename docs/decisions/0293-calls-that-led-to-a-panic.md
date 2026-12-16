# 0293. A panic prints the calls that led to it

- **Status:** Proposed
- **Date:** 2026-12-16
- **Note (2026-12-16):** point 5 is built: native code lists the calls too, in both backends, always. How, and what it costs, is below.
- **Changes:** spec [5.6 and 5.8](../spec/05-errors.md#56-panics)

## Context

A panic printed one place: `at shop.kav:3`. When `price` is called from ten places, that line doesn't say which call passed the wrong value. An error passed on with `try` already lists its steps (5.8).

## Decision

1. A panic prints, under its place, one `  at <file>:<line>` line for each call that led there, innermost first: the form of the error trace.
2. Only places are printed, never a value: an argument may hold a secret (8.7).
3. Of more than 20 calls, the 10 innermost and the 10 outermost are shown, with the number left out between them.
4. The interpreter notes a call only when a panic leaves it, so a program that doesn't panic runs as fast as before.
5. Native code lists the same calls (`kavach run --native` and `kavach build`, with either backend). There is no setting: the size it adds is far under 5% (below).

## In native code

- **The table.** The compiler writes, for each function, where each call in it returns to and the program line of that call: 8 bytes a call. Calls in the standard library's own code, and of runtime functions that never panic, are left out. Nothing reads the table until a panic, which walks the stack with the system's unwinder and looks each return address up (`runtime/native/src/call_places.rs`).
- **Inlined calls are listed.** A call the compiler's own passes put into its caller gives the copied code lines of its own, which say where the code was written and which call it was copied for (`compiler/kir/src/inlined.rs`). Calls LLVM inlines come from its debug information.
- **With Cranelift**, the calls and their lines come from Cranelift as it compiles.
- **With LLVM**, they are read from the object file it wrote (`compiler/backend/llvm/src/call_places.rs`): the calls from its code, their lines and the inlined calls from its DWARF. Two crates read it, `object` (0.37: the file's sections, symbols and relocations) and `gimli` (0.32: the line and inlining tables). Both were already in the build at the same versions, through Cranelift; no new crate and no new feature of another crate comes in. On Windows, LLVM writes DWARF beside CodeView for this, and the linker leaves it out of the program.
- **An object file that can't be read never stops a build:** the table then has no calls, and a panic prints its own place only.
- **Deep recursion.** A native stack can be millions of calls deep, and looking at each takes about a microsecond: past 100,000, the list ends with `… over <n> more calls`, without the outermost 10.
- **The panic's own place only**, as before: a library (`kavach build --lib`), a program for a board, and code swapped in by `kavach run --hot --native`.

Measured on Linux with release builds, before and after (2026-12-16; bytes):

| Program | LLVM before | LLVM after | Cranelift before | Cranelift after |
|---|---|---|---|---|
| hello world | 657,608 | 657,608 | 657,688 | 657,688 |
| `benchmarks/json` | 1,695,176 | 1,711,552 (+1.0%) | 1,707,544 | 1,719,832 (+0.7%) |
| `examples/05-refund-bot` | 5,304,672 | 5,312,864 (+0.2%) | 5,419,432 | 5,448,104 (+0.5%) |
| `benchmarks/http/kavach/bare.kav` | 6,705,144 | 6,713,328 (+0.1%) | 7,905,320 | 8,097,832 (+2.4%) |

Hello world's code grew by 368 bytes, which the file's page padding holds. The tables are 40, 488, 2,240 and 1,876 bytes with LLVM; the rest is the walk in the runtime, shared by every program. With Cranelift most of the growth is what frees a panicking task's values ([0160](0160-a-panic-frees-what-its-task-held.md), its note).

Speed, as instructions run (counted by Valgrind, as the machine was busy): `fib` 767.0 million before and after with LLVM and 1,667.9 million with Cranelift, `lists` 400.4 and 700.4 million, `stacks` 1,000.3 and 1,200.3 million. Each grew by about 5,000 instructions, at its start.

The `kavach` program grew from 70.6 to 71.0 MB (+0.6%), the two crates' readers included. Compiling `kavach-backend-llvm` by itself takes about 11 seconds of processor time instead of 7; reading with `gimli` and `object` is the difference. `kavach build` of the refund bot takes as long as before (8.0 seconds of processor time, the middle of nine runs each).

## Consequences

- The interpreter and native code print the same lines for the same panic, which the cross-checks compare (`tools/cli/tests/native.rs`, `tools/cli/tests/backends.rs`). Only a panic out of stack differs, as each has room for another depth.
- The symbol file beside a program knows the calls the passes inlined, so a debugger or a profiler shows their functions.
- The list of functions in a crash report (14.30) doesn't change.

## Alternatives considered

- **The names of the functions too, as `at shop.kav:6, in total`:** longer lines, in another form than the error trace's, for a name that the line shown leads to.
- **The values of the arguments, as some Python tools show:** one of them may be a password.
- **Every call:** a stack overflow would print 45,000 lines.
- **In native code, the calls as the error trace keeps them,** noted when a call returns by a panic: a panic in the main task ends the program without unwinding.
- **In native code, a build setting:** one more choice to make for under 1% of a program's size. A maintainer can still ask for one.
- **In native code, LLVM's stack maps after each call:** they keep LLVM from optimizing around the call.
