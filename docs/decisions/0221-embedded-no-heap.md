# 0221. Microcontrollers: board packages and the `no_heap` profile

- **Status:** Proposed (for a maintainer's review; nothing is built)
- **Date:** 2026-12-10
- **Changes:** spec [10.19](../spec/10-modules-and-packages/19-boards.md) (a draft); to-do Phase 2, item 12; when built, a new crate `runtime/bare`, a new check `compiler/kir/src/no_heap.rs`, and an `unsafe` exception in `AGENTS.md` section 8 for `runtime/bare`

## Context

Phase 2 item 12 asks for "the `no_heap` profile for ARM Cortex-M and RISC-V, board packages". [platform.md](../vision/platform.md#embedded-and-microcontrollers) sketched it: no heap, so memory use is known when building; no runtime threads; registers through `unsafe` with typed wrappers in a board package; tests on the development machine.

What exists already:

- **Registers.** Volatile `Ptr` reads and writes ([decision 0145](0145-volatile-pointer-access.md)) and `kavach svd`, which writes a typed module from a chip's SVD file (spec 6.5).
- **C in packages.** A package carries C files the build compiles and links ([decision 0182](0182-packages-carry-c-sources.md)), and C can call a named Kavach function as a callback (10.7).
- **The LLVM backend** writes IR text and runs rustup's `opt` and `llc` ([decision 0018](0018-llvm-backend-through-llvm-tools.md)). Those tools generate code for every LLVM target, ARM and RISC-V included, and the same toolchain ships `rust-lld`, a linker for bare ELF files. Cranelift has no 32-bit ARM or 32-bit RISC-V target.

What stands in the way:

- **The runtime.** `runtime/native` is about 25,000 lines of `std` Rust: an allocator and object pool, threads, coroutines through `corosensei` ([decision 0048](0048-tasks-as-coroutines-per-core.md)), console, files and signals through the operating system. None of it runs on a microcontroller.
- **Every value but a number is counted on the heap** in native code (spec 6.1). Records are objects with a header; only scalar replacement keeps some locals in registers, and only when optimizing.
- **The backend assumes its host:** `module.rs` writes an x86-64 triple, `main` hands the program to the runtime's `kv_main`, the stack limit is a thread-local variable, and the C rules for records by value (`c_abi.rs`) know x86-64 and ARM64 only.

## Decision

1. **A board build.** `[build] board = "<name>"` in `kavach.toml` names a dependency that is a board package. `kavach build` then compiles for that board: LLVM backend, the board's target, the `no_heap` profile, and an ELF file. `kavach check` applies the profile; `kavach run` runs the file with the board's `run` command (an emulator); `kavach test` runs on the development machine with the whole language, as before. There is no separate `profile` key: a board has no heap, so naming the board is enough.

2. **What `no_heap` allows: plain values only.** Numbers but `Decimal` and `BigInt`, `Bool`, `Char`, `Ptr`, and records, tuples, unions and optionals made only of those. In a board build they are kept **by value**, as C keeps a `struct`: in registers, on the stack, and module constants in read-only data, never counted. A program can't tell (6.1: values, not references), so this changes no meaning. Text appears only as a literal or a template given straight to `print` or `panic`, written piece by piece. Everything else in the language that needs no heap works: functions, loops, `match`, `!` errors of plain types, contracts, `Drop`, `arena`, `unsafe`, volatile access, `kavach svd` modules, C calls with plain values.

3. **What it forbids.** Values that aren't plain (text made while running, `Bytes`, lists, dicts, sets, `Decimal`, `BigInt`, `Json`, functions as values, interface values, `Shared`, `Weak`, tasks, channels); `alloc` and `free`, which use C's heap; starting tasks in any way; every capability but `Console`, and `ask`. Tasks are left out of the first steps, unlike platform.md's sketch: a scheduler needs a stack per task, and sizing stacks when building is its own design (an open question).

4. **How the compiler checks it.** A new pass, `compiler/kir/src/no_heap.rs`, reads the lowered KIR of the whole program: every function `main` reaches, generics made concrete, the standard library's and dependencies' code included. A value of a type that isn't plain, or a run-time call `runtime/bare` doesn't have, is an error at its line, code `no-heap`:

   ```
   error[no-heap]: this makes a list, which needs the heap; a board has none (spec 10.19)
     --> main.kav:7
   ```

   - It runs **before any optional pass** (10.11), so an optimization never decides whether a program builds.
   - An error inside another package's function is reported at the call in this package that reaches it, naming the function, so a user never has to read the standard library.
   - Not in the checker: types don't show where values are made, and the checker sees generic code before it is made concrete. KIR is also exactly what reaches the backend, so nothing the check passes can still need the heap.
   - Running the same list of run-time calls means the standard library needs no list of "modules allowed on a board": a function is allowed when what it does is.

5. **Code generation.** Only the LLVM backend builds for a board; `--fast` (Cranelift) with a board is an error naming the reason.
   - The board's `target` and `cpu` go to the module's `target triple` and to `llc` (`-mtriple`, `-mcpu`). Code is not position-independent.
   - The C `main` is replaced by `kv_start`, which the board's start code calls. It calls the program's `main`, then `kv_board_halt(0)`.
   - The stack limit (stack overflow is a panic, 5.6) is a plain global, read from `_kv_stack_limit` in the linker script: one thread, no thread-local storage.
   - Plain records, tuples, unions and optionals by value become LLVM aggregates: a union is a tag and the room for its largest variant. This extends to-do step 7, item 3 (11), small records as plain values, from hot loops to every plain value of a board build.
   - `Int` stays 64 bits, two registers on a 32-bit core; `Int32` is the fast choice and the program makes it (an open question).
   - Linking uses `rust-lld` (GNU flavour) from the same toolchain as `llc`, with the board's linker script; no system linker. The board's C files compile with `clang --target=<target> -mcpu=<cpu>`, or `zig cc`; `gcc` can't build for another processor, so a board build needs one of the two.
   - Records passed to C by value need AAPCS and RISC-V rules in `c_abi.rs`; until those are written, they are a compile error on a board.

6. **A runtime of its own: `runtime/bare`** (`kavach-runtime-bare`), a `#![no_std]` Rust `staticlib`, built once per target (`cargo build -p kavach-runtime-bare --target thumbv7m-none-eabi --release`) and shipped beside the host runtime as `<target>/libkavach_runtime_bare.a`. It holds only:
   - printing numbers, `Bool`, `Char` and text through `kv_board_write`, numbers printed by the same code runtime/core uses (that code becomes a `no_std` file both crates share), so a board prints `1.5` as every other system does;
   - panics: overflow, bounds, division by zero, contracts, stack overflow and `panic`, printed as on other systems, then `kv_board_halt(101)`. With no heap there is nothing to unwind or free;
   - 64-bit division, `memcpy` and the other builtins LLVM calls, from Rust's own `compiler_builtins`.

   Nothing from `runtime/native` is linked: no allocator, threads, coroutines or system calls. Its `unsafe` is the calls of the board's two C functions and the exported symbols, each with a `SAFETY:` comment. Accepting this record adds that exception to `AGENTS.md` section 8.

7. **A board package** is an ordinary package with a `[board]` table (`target`, `cpu`, `linker_script`, optional `run`) and C files (10.7). The C gives the vector table and the reset handler (copy `.data`, zero `.bss`, call `kv_start`), `kv_board_write` and `kv_board_halt`. Its Kavach code gives the rest: the chip's `kavach svd` module and safe functions over it. No new syntax: only the `[board]` table and `[build] board` are new.

8. **Interrupts come later**, through what exists: the board's vector table calls a table of handlers, and a Kavach `fn()` goes into it as a C callback (10.7). Without a heap or `Shared`, an interrupt can't break a count or a lock in the middle of a change: it shares state with `main` only through `unsafe` pointers, read and written volatile. A safe way to share a value (one that masks interrupts while it is changed) is an open question.

9. **Testing without hardware.** QEMU runs the built file:
   - `qemu-system-arm -M lm3s6965evb` for Cortex-M3: output on semihosting or UART0, the exit code through semihosting's `SYS_EXIT_EXTENDED`;
   - `qemu-system-riscv32 -M virt`: output on the 16550 UART at `0x1000_0000`, the exit code through the test device at `0x10_0000`.

   Two test boards are needed in the repository, beside the tests that use them (where: a question below). A Rust test in `tools/cli/tests/` builds small programs for each and compares the output and the exit code: printing, a panic giving 101, overflow, a stack overflow, `!` errors, a record by value, an `svd` module over QEMU's UART. These run on the build server, which has QEMU. The `no-heap` errors need no emulator: they are conformance tests in `tests/conformance/10-modules-and-packages/`, one per forbidden kind, and run everywhere.

10. **First target: Cortex-M3, `thumbv7m-none-eabi`, on QEMU's `lm3s6965evb`.** Its code runs on every Cortex-M3, M4 and M7, the most common microcontrollers, and it is the board the Rust embedded book proves this path on. (`lm3s6965evb` is a Cortex-M3, not an M4.) Next, each needing only a board package and a `runtime/bare` build: Cortex-M4F with hardware floats (`thumbv7em-none-eabihf`, QEMU `mps2-an386`) and RISC-V (`riscv32imac-unknown-none-elf`, QEMU `virt`).

### Order of work

1. The check, `runtime/bare`, the target in the backend, `rust-lld`, the `lm3s6965` test board: programs of numbers, `Bool`, `Char`, `Ptr` and printed text, run under QEMU.
2. Plain records, tuples, unions and optionals by value; `!` errors; `kavach svd` modules on a board.
3. The RISC-V `virt` board and a Cortex-M4F board.
4. Interrupts.

## Consequences

- A board program's memory use is fixed when it is built: no allocator, no fragmentation, no running out of memory while it runs. Stack depth is the one thing left to measure (a stack-size report is a later tool).
- The board runtime is small (a few hundred lines) and separate, so `runtime/native` doesn't change, and desktop programs pay nothing.
- Board programs are smaller Kavach: no lists or text building. Most firmware is written this way in C and Rust (`no_std` without `alloc`), so this is the common case, not a toy.
- Plain values by value is work the LLVM backend needs anyway for speed (to-do step 7, item 3 (11)); the board build is where it must cover every case.
- The server image needs QEMU's system emulators, the Rust targets and `clang` (below).

## Alternatives considered

- **`runtime/native` on `no_std` + `alloc` with a fixed heap from the board.** Keeps the whole language, but memory use isn't known when building, reference counts and the pool must be made safe against interrupts, and it means porting 25,000 lines. A heap on a board stays an open question, for programs that need it.
- **A `no_heap` mark on single functions** (`#[no_heap] fn`). A board needs the whole program checked; checking one function of a desktop program (an audio callback) is useful, and stays an open question.
- **A `profile = "no_heap"` key beside `board`.** Two settings where one implies the other.
- **Cranelift.** It has no 32-bit ARM or RISC-V target.
- **The start code in Kavach.** It needs sections, naked functions and inline assembly, which are Phase 3's bare-metal work (platform.md). C does it in 40 lines today.
- **The GNU `arm-none-eabi` toolchain for linking.** `rust-lld` is already in the toolchain Kavach uses; one fewer thing to install.
- **Only text literals, never templates, in `print`.** Templates written piece by piece cost nothing and make printing numbers readable.

## For a maintainer's review

1. `[build] board` alone turns on `no_heap`, with no `profile` key.
2. Text only as literals and templates straight into `print` and `panic`.
3. No tasks on a board in the first steps (platform.md had a small scheduler).
4. `Int` stays 64 bits on 32-bit cores.
5. The first target: Cortex-M3 on `lm3s6965evb` (not an M4, as asked), RISC-V `virt` third in the order of work.
6. Where the test boards live (proposed: `tests/boards/<name>/`, a new folder with a README), and whether real board packages live in their own repositories, as drivers do.
7. The build server needs `qemu-system-arm` and `qemu-system-misc` (RISC-V), `rustup target add thumbv7m-none-eabi` (later `thumbv7em-none-eabihf` and `riscv32imac-unknown-none-elf`), and `clang`, if it isn't there. The job image has `qemu-user-static` only, which runs Linux programs, not boards.
