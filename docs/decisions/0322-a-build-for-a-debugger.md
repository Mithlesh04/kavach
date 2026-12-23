# 0322. A build for a debugger

- **Status:** Accepted (a maintainer, 2026-12-23)
- **Date:** 2026-12-23

## Context

Every program `kavach build` writes has a symbol file beside it with line tables ([decision 0213](0213-symbols-beside-the-program.md)). The VS Code extension uses it: `F5` builds the program and starts the system's debugger, which stops at Kavach lines, steps and shows the call stack. It didn't show the values of variables. The compiler didn't keep the names of locals past lowering, and an optimized program keeps few values where a debugger can find them.

A maintainer chose on 2026-12-23: the names of locals are recorded in every build, and `F5` builds without optimizing, so every value shows. `kavach build` keeps optimizing as before.

## Decision

- Each KIR function keeps the names of its parameters and variables (`Function::names`). The LLVM backend describes each one of a number, `Bool` or `Char` type in the symbol file (DWARF on Linux, CodeView on Windows), in every build.
- `kavach build --debug` makes a build for a debugger: LLVM doesn't optimize it (`-O0`), and the optional passes (spec 10.11) don't run, so each variable keeps its own place and each line its code. It is a flag only; `kavach.toml` has no setting for it, as editors are what pass it.
- Text lives in an object whose layout is the runtime's own, which a debugger can't read. In a `--debug` build each text variable has a copy of its first 127 bytes on the stack, ended by a zero byte, which the runtime's `kv_debug_text` writes each time the variable changes; the symbol file describes the variable as that C text. An optimized build has no copy and doesn't describe text.
- A program built with `--debug` lists it among its options (`kavach version`).

## Consequences

- In VS Code, a stopped program shows its variables and parameters, numbers, `Bool` and text, in the C/C++ extension's and CodeLLDB's debuggers.
- A `--debug` program runs slower than an optimized one, and each text variable takes 136 more bytes of stack.
- Optimized symbol files are a little bigger, and a debugger shows the variables an optimized program kept.
- Not yet: lists, maps, records, unions and optionals; text longer than 127 bytes shows cut; text changed in place, not stored again, shows its old value until it is stored. 2026-12-24: lists, maps, records, unions and optionals now show, and text in full, as their text ([decision 0325](0325-every-value-for-a-debugger.md)); a value changed in place without a store still shows its old text.

## Alternatives considered

- **Describe the runtime's text object in the symbol file.** Its layout is a Rust enum, which Rust doesn't fix, and a short and a long text keep their bytes in different places; no debugger reads that from DWARF or CodeView alone.
- **Pretty printers for gdb, LLDB and Visual Studio.** Three scripts in three languages, each loaded differently; the copy works in all three with nothing to install.
- **Optimize `F5`'s build too.** Fast, but most values show as "optimized out", and stepping jumps between lines.
- **A `[build] debug` setting.** Only editors need the build; a setting would add a mode a project could ship by mistake.
