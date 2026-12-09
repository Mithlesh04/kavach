# 10.19 Boards and the `no_heap` profile

**A draft, for a maintainer's review** ([decision 0221](../../decisions/0221-embedded-no-heap.md), Proposed). Nothing here is built yet.

A microcontroller has no operating system and a few kilobytes of memory. Kavach builds programs for one through a **board package**: a package that says which processor the board has, how its memory is laid out and how it starts. A program built for a board uses the **`no_heap` profile**: it keeps every value in registers, on the stack or in the program's read-only data, so its memory use is known when it is built.

```toml
# kavach.toml of the program
[package]
name = "blink"

[dependencies]
lm3s6965 = { path = "../boards/lm3s6965" }

[build]
board = "lm3s6965"
```

```kavach
fn main() {
    let n: Int32 = 0
    while n < 3 {
        print(`tick {n}`)       // written piece by piece: no text is made
        n += 1
    }
}
```

- `[build] board` names a dependency that is a board package. With it, `kavach build` writes `blink.elf` for that board, through the LLVM backend, with the `no_heap` profile.
- `kavach check` applies the profile too, so an editor shows its errors.
- `kavach run` builds the program and runs it with the board's `run` command, an emulator such as QEMU. A board without `run` can't be run this way, and `kavach run` says so.
- `kavach test` runs on the development machine, with the whole language: tests may use lists and text. Registers are faked with memory of the test's own (6.5).

## What `no_heap` allows

**Plain values**, which never need the heap:

| Plain | Not plain |
|---|---|
| Numbers but `Decimal` and `BigInt`; `Bool`; `Char`; `Ptr` | Text made while running, `Bytes`, lists, dicts, sets, `Decimal`, `BigInt`, `Json` |
| Records, tuples, unions and optionals whose parts are all plain | Functions as values (lambdas, a function's name passed on), interface values |
| | `Shared`, `Weak`, tasks, channels |

- Plain values are kept by value: in registers, on the stack, and module constants in read-only data. They are never counted.
- **Text** appears only as a literal or a template given straight to `print` or `panic`. A template's parts are written one after another; no text is made.
- Functions, loops, `if`, `match`, `!` errors of plain types, contracts (chapter 7), `Drop` (6.1), `arena` blocks, `unsafe` with `Ptr.at`, pointer reads and writes, volatile access (6.5), C functions (10.7) taking and giving plain values, and modules written by `kavach svd` all work.
- `print` writes through the board (below). It needs `Console`, as everywhere.

## What it forbids

Each is a compile error with the code `no-heap` (13), at the line that needs it:

- a value that isn't plain, whatever makes it;
- `alloc` and `free` (6.4), which use C's heap;
- `spawn`, `parallel_map`, `on cores` and every other way to start a task (chapter 9);
- every capability but `Console`, `ask`, and anything else that needs an operating system.

```kavach
fn main() {
    const xs = [1, 2, 3]        // error[no-heap]: this makes a list, which needs the heap; a board has none
    print(xs.len())
}
```

The profile covers every function `main` reaches, the standard library's and other packages' too. A function in another package that needs the heap is reported at the call in this package that reaches it, naming that function.

The check reads the program before any optional pass runs (10.11): an optimization never decides whether a program builds.

## Panics on a board

A panic (5.6) writes `panic: <message>` and `  at <file>:<line>` through the board, then stops the program with code 101 through the board's `halt`. Nothing is unwound or dropped. On an emulator, the code is the emulator's exit code.

## Board packages

A board package is a package with a `[board]` table and C files (10.7):

```toml
[package]
name = "lm3s6965"
unsafe = true

[board]
target = "thumbv7m-none-eabi"      # LLVM's name for the processor and its rules
cpu = "cortex-m3"
linker_script = "link.ld"           # where flash and RAM are
run = ["qemu-system-arm", "-M", "lm3s6965evb", "-nographic",
       "-semihosting-config", "enable=on,target=native", "-kernel", "{elf}"]

[c]
sources = ["c/startup.c"]
```

| Key | Means |
|---|---|
| `target` | The processor family, as LLVM names it: `thumbv7m-none-eabi`, `thumbv7em-none-eabihf`, `riscv32imac-unknown-none-elf` |
| `cpu` | The exact processor, for LLVM's choice of instructions |
| `linker_script` | The linker script, relative to `kavach.toml`. It defines `_kv_stack_limit`, the lowest address the stack may reach |
| `run` | Optional: the command that runs the built file; `{elf}` is its path |

Its C files give three things:

- the start: the vector table and the reset handler, which sets up memory and calls `kv_start`, the program's `main`;
- `void kv_board_write(const uint8_t *bytes, size_t len)`, where `print` and panics write, such as a UART;
- `void kv_board_halt(int32_t code)`, which never returns: on an emulator it ends the run with `code`; on a chip it may stop at a breakpoint or loop.

Its Kavach code gives the rest: the chip's registers as a `kavach svd` module (6.5), and safe functions over them, such as `led.on()`. A program uses them as any package's functions.
