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

@@SIZES@@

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
