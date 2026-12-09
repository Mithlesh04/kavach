# 0211. Native hot reload

- **Status:** Proposed (built 2026-12-09; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes, once accepted:** spec [10.5](../spec/10-modules-and-packages/05-command-line.md) ("Running hot in native code"); `compiler/backend/cranelift/src/hot.rs`; `compiler/driver/src/hot_changes.rs`; `tools/cli/src/watch.rs`

## Context

`kavach run --hot` (spec 10.5) swaps changed function bodies into a running program, keeping its values, but only in the interpreter. The interpreter can't call C (10.7), so a game whose engine uses a C package (a physics or audio library) loses hot reload. The game session asked for it in native code before its first C package.

Cranelift's JIT once had a `hotswap` mode, where calls went through a table it kept; Cranelift 0.125, the version Kavach uses, no longer has it. And native code knows each kind of heap value by a number given as the program is lowered, so a new version of the program must keep those numbers to share values with the old one.

## Decision

- **The command:** `kavach run --hot --native`, the flags that exist, not `--hot` choosing native code by itself when the program calls C. A program that runs in both engines can be hot in either.
- **Generations:** each version of the program is compiled by Cranelift into a JIT module of its own, never freed, so code still running in an old version (the loop in `main`) goes on as it was.
- **A table of addresses per generation:** with hot reload on, each call of a program function loads its target from the generation's table and calls it. Swapping in a new generation points every generation's table at the new code of each function it also has, found by name, parameters, result and failing. C functions are called directly, and a closure's own function is never swapped: a closure keeps the code it was made with, as a lambda does in the interpreter, since a new version may capture other values.
- **What must not change:** the kinds of heap values, by number, and the slots of module constants kept once per thread (spec 1.13). A change that moves them runs the program again from its start, saying so. Changes the interpreter can't swap (a type, a signature) run it again in native code too, with the same messages (`compiler/driver/src/hot_changes.rs`, shared by both engines).
- **No new `unsafe`:** the tables are Rust atomics, given to the JIT as a symbol, and the program's entry is called through the one call of `run_entry` that decision 0178 allows, now on a thread of its own while the compiling thread waits for changes.
- **Restarting:** a native program's thread can't be stopped from outside, so `kavach run --hot --native` runs the program in a child process; to run it again from its start, the child says why and ends, and the parent starts a new one.
- **Passes:** inlining between functions is off when running hot, so a changed function is never left inside an unchanged caller.

## Consequences

- A game with C packages keeps its level, its window and its C libraries' state while its Kavach functions change.
- Calls are a little slower when running hot: one load before each call of a program function, and no inlining between functions.
- An edit whose bodies make a kind of value the program didn't make before (its first `[Point]`) runs the program again from its start in native code, while the interpreter swaps it. Keeping the values there would need the lowering to number kinds of values the same way in each version, and the runtime to take new kinds while it runs.
- Old generations' code is never freed while the program runs; each edit adds its compiled code.
- Crash reports (spec 14.30) name the functions of the first generation only.

## Alternatives considered

- **`--hot` native whenever the program calls C:** one flag fewer to type, but the engine would change under a program as it gains its first C call, and a program couldn't choose the interpreter.
- **C calls in the interpreter:** hot reload as it is reaches C, but it needs `unsafe` in `compiler/interp` and its own record, and the state kept across a reload is still not solved for native-only features.
- **A copy of the old `hotswap` (a table inside one JIT module, functions redefined in place):** Cranelift 0.125 can't redefine a function in a module; a module per generation does the same with what it has.
- **Writing new addresses into a data object of the JIT module:** needs `unsafe` writes to raw memory; Rust atomics do it safely.
