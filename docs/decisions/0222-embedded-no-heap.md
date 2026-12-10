# 0222. Microcontrollers: board packages and the `no_heap` profile

- **Status:** Accepted (a maintainer, 2026-12-10; the form of text buffers, `String<max: n>`, is for a maintainer's review)
- **Date:** 2026-12-10
- **Changes:** spec [10.19](../spec/10-modules-and-packages/19-boards.md); to-do Phase 2, item 12; a new crate `runtime/bare`; a new check `compiler/kir/src/no_heap.rs`; the LLVM backend's board target; an `unsafe` exception in `AGENTS.md` section 8 for `runtime/bare`

## Context

Phase 2 item 12 asks for "the `no_heap` profile for ARM Cortex-M and RISC-V, board packages". [platform.md](../vision/platform.md#embedded-and-microcontrollers) sketched it: no heap, so memory use is known when building; tasks on a small scheduler; registers through `unsafe` with typed wrappers in a board package; tests on the development machine.

What exists already:

- **Registers.** Volatile `Ptr` reads and writes ([decision 0145](0145-volatile-pointer-access.md)) and `kavach svd`, which writes a typed module from a chip's SVD file (spec 6.5).
- **C in packages.** A package carries C files the build compiles and links ([decision 0182](0182-packages-carry-c-sources.md)), and C can call a named Kavach function as a callback (10.7).
- **Limits in types.** `[T]<max: n>` and `[T]<len: n>` (spec 2.2, [decision 0137](0137-numbers-in-types.md)) already say how many items a list holds, in every engine.
- **Tasks take turns** only where they wait (spec 9.7), so one thread can run them as the language defines.
- **The LLVM backend** writes IR text and runs rustup's `opt` and `llc` ([decision 0018](0018-llvm-backend-through-llvm-tools.md)). Those tools generate code for every LLVM target, ARM and RISC-V included. Cranelift has no 32-bit ARM or 32-bit RISC-V target.

What stands in the way:

- **The runtime.** `runtime/native` is about 25,000 lines of `std` Rust: an allocator and object pool, threads, coroutines through `corosensei` ([decision 0048](0048-tasks-as-coroutines-per-core.md)), console, files and signals through the operating system. None of it runs on a microcontroller.
- **Every value but a number is counted on the heap** in native code (spec 6.1).
- **The backend assumes its host:** it writes an x86-64 triple, `main` hands the program to the runtime's `kv_main`, and the stack limit is a thread-local variable.

## Decision

1. **A board build.** `[build] board = "<name>"` in `kavach.toml` names a dependency that is a board package. `kavach build` then compiles for that board: LLVM backend, the board's target, the `no_heap` profile, and an ELF file. Naming the board is the only switch: there is no `profile` key. `kavach check` applies the profile; `kavach run` runs the file with the board's `run` command (an emulator); `kavach test` runs on the development machine with the whole language.

2. **What `no_heap` allows.** Values whose size is known when building, kept **by value** (in registers, on the stack, module constants in read-only data), never counted. A program can't tell (6.1: values, not references), so this changes no meaning.
   - **Plain values:** numbers but `Decimal` and `BigInt`, `Bool`, `Char`, `Ptr`, and records, tuples, unions and optionals made only of values this list allows.
   - **Fixed-capacity lists:** `[T]<max: n>` and `[T]<len: n>` with `n` known when building and `T` allowed: room for `n` items and a count, in place. Copying one copies its items. Lists keep their spec 2.2 meaning: a `push` past `max` panics.
   - **Text buffers:** `String<max: n>`, text of at most `n` bytes, in place (for a maintainer's review: the smallest form, `max` as on lists; it is new to the language, so spec 2.1 gets it for every engine). A text literal is kept in read-only data. A template given straight to `print` or `panic` is written piece by piece.
   - **Tasks:** `spawn`, `.wait()` and `Channel<T>(capacity: n)` with `n` known when building, on a scheduler of one thread (item 7).
   - Everything else that needs no heap: functions, loops, `match`, `!` errors of allowed types, contracts, `Drop`, `arena`, `unsafe`, volatile access, `kavach svd` modules, C calls with plain values.

3. **What it forbids.** Lists, dicts, sets and rings without a limit known when building, text made while running outside a `String<max: n>`, `Bytes`, `Decimal`, `BigInt`, `Json`, functions as values, interface values, `Shared` and `Weak` (tasks share through channels), `alloc` and `free` (C's heap), `parallel_map` and `on cores`, every capability but `Console`, and `ask`.

4. **How the compiler checks it.** A new pass, `compiler/kir/src/no_heap.rs`, reads the lowered KIR of the whole program: every function `main` reaches, generics made concrete, the standard library's and dependencies' code included. A value of a type it doesn't allow, or a run-time call `runtime/bare` doesn't have, is an error at its line, code `no-heap`:

   ```
   error[no-heap]: this makes a list without a limit, which needs the heap; a board has none (spec 10.19)
     --> main.kav:7
   ```

   - It runs **before any optional pass** (10.11), so an optimization never decides whether a program builds.
   - An error inside another package's function is reported at the call in this package that reaches it, naming the function.
   - Not in the checker: types don't show where values are made, and the checker sees generic code before it is made concrete. KIR is exactly what reaches the backend, and checking run-time calls against one list means the standard library needs no list of "modules allowed on a board".

5. **Code generation.** Only the LLVM backend builds for a board; Cranelift with a board is an error naming the reason.
   - The board's `target` and `cpu` go to the module's `target triple` and to `llc`. Code is not position-independent.
   - The C `main` becomes `kv_start`, which the board's start code calls. It runs the program's `main`, then `kv_board_halt(0)`.
   - The stack limit (5.6) is a plain global set from `_kv_stack_limit` in the linker script, and from each task's stack when the scheduler switches.
   - Allowed values that native code counts elsewhere become LLVM aggregates: a record or tuple its fields, a union a tag and the room for its largest variant, a fixed-capacity list or text buffer a count and `n` items. This extends to-do step 7, item 3 (11), small records as plain values, from hot loops to every value of a board build.
   - *Built 2026-12-10, a choice made overnight (Proposed; alternatives below):* not as LLVM aggregates but as a KIR pass, `compiler/kir/src/by_value.rs`, so the backend needs nothing new: each value becomes its *leaves*, one local each (a union: its variant's number, then one place per field position and type). A parameter becomes its leaves; a result gives its first leaf and leaves the others in the eight `inout` slots for the caller to take; a failing function gives 1 as its error, with the error's leaves in the slots after the value's. `print` is written once per form of a union or optional, under an `if`. Alternatives: LLVM aggregates passed by pointer (more backend code, no slot limit); objects in frame slots copied on assignment (keeps the backend's counting, but every store must copy).
   - *Lists, built 2026-12-10 the same way (Proposed):* a list of numbers is three leaves, its length, its limit and its items' address, in the frame of the function that made it (`RtOp::BoardBuffer`); each list variable has room for the most any value given to it holds, found from the program, not from the list's type, so lowering didn't change (the alternative, the limit carried in KIR's types, touches every list path of lowering). A list from a literal that never grows needs no limit.
   - *Text, built 2026-12-10 the same way (Proposed):* a text variable is two leaves, its length and its bytes' address; one given only literals points at them, one given a `String<max: n>`'s text has a room in its function's frame, and text is written into it piece by piece by the `print` code, through `RtOp::BoardCapture`, which sends what is printed into the room. Elsewhere `String<max: n>` is a `String` checked where text is given to it (`RtOp::StrFit`).
   - *Text in values and given back, lists of records, built 2026-12-10 (Proposed):* a text inside a record, union, tuple or optional is two of its leaves; a variable holding text written while running has a room for it, sized from the program (`by_value/text_info.rs`), and a function giving such text back writes it into a room its caller passes as a hidden argument. For that size the checker notes every place text is given to a `String<max: n>`, even where it surely fits, so the limit is in KIR (`RtOp::StrFit`); the alternative, the limit in KIR's types, touches every text path of lowering. A list of records keeps each item as its leaves, a word each.
   - `Int` stays 64 bits, two registers on a 32-bit core (a maintainer, 2026-12-10). `Int32` is the fast choice, and the program makes it.
   - Linking uses `ld.lld` (or `rust-lld`) with the board's linker script. The board's C files compile with `clang --target=<target> -mcpu=<cpu>`.
   - Records passed to C by value need AAPCS and RISC-V rules in `c_abi.rs`; until then they are a compile error on a board.

6. **A runtime of its own: `runtime/bare`** (`kavach-runtime-bare`), a `#![no_std]` Rust `staticlib`, built for each board target (`cargo build -p kavach-runtime-bare --target thumbv7m-none-eabi --release`). It holds only:
   - printing numbers, `Bool`, `Char` and text through `kv_board_write`, numbers printed as on every other system;
   - panics (overflow, bounds, division by zero, contracts, stack overflow, `panic`), printed as on other systems, then `kv_board_halt(101)`. With no heap there is nothing to unwind or free;
   - the scheduler (item 7);
   - 64-bit division, `memcpy` and the other builtins LLVM calls, from Rust's own `compiler_builtins`.

   Nothing from `runtime/native` is linked. Its `unsafe` is: calling the board's C functions, the exported symbols, the scheduler's stack switch, and reading and writing task slots from the generated code; each with a `SAFETY:` comment.

7. **The scheduler.** One thread, tasks as spec 9.7 orders them: a task runs until it waits (`.wait()`, a channel's `put` or `take`, a function that spawned tasks returning, 9.2), then the task that became ready first runs.
   - **Stacks:** a pool of `[build] tasks` stacks (default 4) of `[build] task_stack` bytes each (default 2048), in the program's RAM, set aside when it is linked. `main` runs on the board's own stack. A `spawn` when every stack is in use panics: `all 4 task stacks are in use: raise [build] tasks`.
   - **A task's value** is kept in its slot until `.wait()` reads it. `Task<T>` is the slot's number and a count that tells a reused slot apart.
   - **Channels** are a ring of `n` items and two counts, kept in the frame of the function that made it. Their ends can't leave that function (returned, or stored in something made outside it), checked as an arena's values are (6.3): the function waits for its tasks when it returns (9.2), so no task outlives the ring.
   - If every task waits and none can go on, the program panics, as spec 9.4 says.
   - Switching stacks is a few instructions of assembly per processor family (`core::arch::global_asm!`), in `runtime/bare`.
   - *Built 2026-12-10 (Proposed where it differs):* `runtime/bare/src/tasks.rs` for Cortex-M; the line of tasks waiting their turn is first in, first out, and a task that waits rechecks what it waits for when its turn comes, so a deadlock is found when every task has had turns with nothing changing. `spawn` puts what the task captured in its slot and starts a *starter* function made by `by_value/tasks.rs`. Two simplifications for now: a panic in any task ends the program, and a spawned function's error ends it too, since an error of any type (`Error`) isn't kept by value.

8. **A board package** is an ordinary package with a `[board]` table (`target`, `cpu`, `linker_script`, optional `run`) and C files (10.7). The C gives the vector table and the reset handler (copy `.data`, zero `.bss`, call `kv_start`), `kv_board_write` and `kv_board_halt`. Its Kavach code gives the chip's `kavach svd` module and safe functions over it. **Real board packages live in repositories of their own**, as drivers do; the boards the tests use live in `tests/boards/<name>/` (a maintainer, 2026-12-10).

9. **Interrupts come later**, through what exists: the board's vector table calls a table of handlers, and a Kavach `fn()` goes into it as a C callback (10.7). A safe way to share a value between a handler and the tasks is an open question.

10. **Testing without hardware.** QEMU runs the built file: `qemu-system-arm -M lm3s6965evb` (output on semihosting, the exit code through semihosting's `SYS_EXIT_EXTENDED`) and, next, `qemu-system-riscv32 -M virt`. A Rust test in `tools/cli/tests/` builds the programs in `tests/boards/` for their board, runs them in QEMU, and compares the output and exit code with what each program's comments say. It runs where QEMU is installed (the build server) and says so where it isn't. The `no-heap` errors need no emulator: they are conformance tests in `tests/conformance/10-modules-and-packages/`, one per forbidden kind.

11. **First target: Cortex-M3, `thumbv7m-none-eabi`, on QEMU's `lm3s6965evb`** (a maintainer, 2026-12-10). Its code runs on every Cortex-M3, M4 and M7. Next, each a board package and a `runtime/bare` build: Cortex-M4F (`thumbv7em-none-eabihf`, QEMU `mps2-an386`) and RISC-V (`riscv32imac-unknown-none-elf`, QEMU `virt`).

### Order of work

1. Step 1: board packages, the check, `runtime/bare`, the thumbv7m build, fixed-capacity lists, text buffers and the scheduler, run in QEMU.
2. Records, tuples, unions and optionals by value; `!` errors; `kavach svd` modules on a board.
3. The RISC-V `virt` board and a Cortex-M4F board.
4. Interrupts.

## Consequences

- A board program's memory use is fixed when it is built: no allocator, no fragmentation, no running out of memory while it runs. Stack depth is the one thing left to measure.
- The board runtime is small and separate, so `runtime/native` doesn't change, and desktop programs pay nothing.
- Board programs write lists and text with a limit. Most firmware is written this way in C and Rust (`no_std` without `alloc`, `heapless`), so this is the common case.
- `String<max: n>` is new for every program, not only boards.

## Alternatives considered

- **`runtime/native` on `no_std` + `alloc` with a fixed heap from the board.** Keeps the whole language, but memory use isn't known when building, and it means porting 25,000 lines. A heap on a board stays an open question.
- **A `no_heap` mark on single functions.** A board needs the whole program checked; checking one function of a desktop program stays an open question.
- **A `profile = "no_heap"` key beside `board`.** Two settings where one implies the other.
- **Tasks on preemptive threads, or no tasks.** Preemption needs locks the language doesn't have on a board; no tasks would leave out the most common firmware shape, a few loops waiting on each other.
- **Channels with storage of their own, kept anywhere.** That needs a heap, or a static count of channels the program makes; keeping the ring in its maker's frame needs neither.
- **The start code in Kavach.** It needs sections, naked functions and inline assembly, which are Phase 3's bare-metal work. C does it in a few dozen lines today.
- **A fixed text type of its own (`Text<64>`).** `max` already means "at most" on lists, dicts, sets and rings.
