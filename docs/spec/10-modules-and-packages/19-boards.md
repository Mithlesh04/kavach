# 10.19 Boards and the `no_heap` profile

A microcontroller has no operating system and a few kilobytes of memory. Kavach builds programs for one through a **board package**: a package that says which processor the board has, how its memory is laid out and how it starts. A program built for a board uses the **`no_heap` profile**: it keeps every value in registers, on the stack or in the program's read-only data, so its memory use is known when it is built ([decision 0222](../../decisions/0222-embedded-no-heap.md)).

```toml
# kavach.toml of the program
[package]
name = "blink"

[dependencies]
lm3s6965 = { path = "../boards/lm3s6965", unsafe = true }   # its C files are unsafe (10.12)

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

- `[build] board` names a dependency that is a board package; one with no `[board]` is an error (`settings`, 13.6). With it, `kavach build` writes `blink.elf` for that board, through the LLVM backend, with the `no_heap` profile. Naming a board is the only switch.
- `kavach check` applies the profile too, so an editor shows its errors.
- `kavach run` builds the program and runs it with the board's `run` command, an emulator such as QEMU. A board without `run` can't be run this way, and `kavach run` says so, with exit code 1.
- `kavach test` runs on the development machine, with the whole language: tests may use lists without a limit, and text. Registers are faked with memory of the test's own (6.5).

## What `no_heap` allows

Values whose size is known when building:

| Allowed | Not allowed |
|---|---|
| Numbers but `Decimal` and `BigInt`; `Bool`; `Char`; `Ptr` | `Decimal`, `BigInt`, `Bytes`, `Json` |
| Records, tuples, unions and optionals of allowed values | Functions as values (lambdas, a function's name passed on), interface values |
| `[T]<max: n>` and `[T]<len: n>` (2.2), `n` known when building | Lists, dicts, sets and rings without such a limit |
| `String<max: n>`, and text literals | Text made while running, outside a `String<max: n>` |
| `Task<T>`, and the two ends of a `Channel<T>(capacity: n)`, `n` known when building | `Shared`, `Weak` |

- Allowed values are kept by value: in registers, on the stack, and module constants in read-only data. They are never counted. Copying a list copies its items.
- A list without a limit is allowed while it never grows: a literal such as `const pins = [2, 3, 5]` has a length known when building. Growing one (`push`, `insert`) is an error: give it a type with `max` (a maintainer's choice, 2026-12-10).
- A list's items are numbers, `Bool`s, `Char`s, or records, tuples, unions and optionals of those, each kept as its parts, item after item: `[Reading]<max: 8>`. `insert`, `remove`, `remove_many` and `swap` move the items where they are; what `remove_many` gives back has room for as many items as the list. `remove_many` takes a list of positions; a range given to it isn't built yet. A list is kept on its own, not inside a record, a union or another list; a function can't give one back, and a list of text isn't built, yet.
- A template given straight to `print` or `panic` is written piece by piece; no text is made.
- Functions, loops, `if`, `match`, `!` errors of allowed types, contracts (chapter 7), `Drop` (6.1), `arena` blocks, `unsafe` with `Ptr.at`, pointer reads and writes, volatile access (6.5), C functions (10.7) taking and giving plain values, and modules written by `kavach svd` all work.
- `print` writes through the board (below). It needs `Console`, as everywhere.

```kavach
fn main() {
    let readings: [Int32]<max: 8> = []
    for i in 0..5 {
        readings.push(Int32(i) * 3)
    }
    let total: Int32 = 0
    for r in readings {
        total += r
    }
    print(`sum: {total}`)        // sum: 30
    print(readings)              // [0, 3, 6, 9, 12]
}
```

### Text buffers: `String<max: n>`

`String<max: n>` is text of at most `n` bytes (2.1), in every program. On a board it is kept in place: `n` bytes in the frame of the function whose variable it is. Text given to it, a literal, a template, `+` or `+=`, is written straight into those bytes, piece by piece, as `print` writes a template; no text is made. Text that doesn't fit panics, as everywhere: `text of 40 bytes doesn't fit String<max: 32>`.

```kavach
fn main() {
    const total: Int32 = 30
    let line: String<max: 32> = "sum: "
    line += `{total}`
    print(line)                  // sum: 30
    print(line.is_full())        // false
}
```

- A text literal stays in the program's read-only data. A variable given only literals points at them: `const name = "pump"`.
- A function takes text as a parameter, and reads it where it is.
- Text may be a field of a record, a union, a tuple or an optional. A variable holding such a value has a room for each text written while running, as large as the `max` of what it is given, and the text is copied in when the variable is given a value. Literals are pointed at, not copied.
- **A function that makes text says how long it can get:** `-> String<max: 12>`. A board can't ask for memory while it runs, so the caller sets that much room aside before the call, and the function writes its text there. Without a `max`, nobody knows how much room to set aside, so it is an error: `text given back whose size isn't known when building`.
- **A function that gives back only literals needs no `max`:** they are in the program already, so nothing is written. `fn name(on: Bool) -> String { if on { "on" } else { "off" } }` is allowed. With a `max`, a function may give back either, as `label` below does.
- `s = "x" + s` works: what `s` had is copied aside first.
- Text's `len`, `is_empty`, `==`, `!=`, `starts_with`, `ends_with` and `contains` (with a `String` or a `Char`), slices `s[a:b]`, and `for c in s.chars()` work on a board. A slice is the same bytes, read where they are; given to a `String<max: n>` it is copied. Text's other methods are not built yet.

```kavach
type Pump {
    name: String<max: 16>
    flow: Int32
}

fn label(n: Int32) -> String<max: 12> {
    if n == 0 {
        return "none"            // a literal: given back as it is
    }
    `n{n}`                       // written into the caller's room
}

fn main() {
    let p = Pump(name: "main", flow: 3)
    p.name = `pump {label(p.flow)}`
    print(p)                     // Pump(name: "pump n3", flow: 3)
    print(p.name.starts_with("pump"), p.name[5:])   // true n3
}
```

### Tasks

`spawn`, `.wait()` and channels work as chapter 9 says, on one thread: a task runs until it waits, for a task or a channel, and then the task that became ready first runs (9.7).

```kavach
fn count(to: Int32, out: Sender<Int32>) {
    for i in 1..=to {
        out.put(i)
    }
    out.close()
}

fn main() {
    const (send, receive) = Channel<Int32>(capacity: 2)
    const t = spawn count(3, send)
    for n in receive {
        print(n)                 // 1, 2, 3
    }
    t.wait() catch _ => {}
}
```

- Each task runs on one of `[build] tasks` stacks (default 4), of `[build] task_stack` bytes each (default 2048), set aside when the program is linked. `main` runs on the board's own stack. A `spawn` when every stack is in use panics: `all 4 task stacks are in use: raise [build] tasks`.
- A channel's items are kept in the function that made it. Its ends can't leave that function: returning one, or storing it in something made outside it, is a compile error (`board`, 13.6), as for an arena's values (6.3).
- When every task waits and none can go on, the program panics (9.4).
- `try_put` and `try_take` never wait (9.4). One that finds no room, or no value, first gives the other tasks a turn, so a loop that tries again lets them run (a maintainer's choice, 2026-12-10).
- A panic in any task ends the program, as one in `main` does. A spawned function that fails with an error ends it too: a board doesn't keep a task's error for `wait` yet (a maintainer's choice, 2026-12-10).
- There is no clock yet, so no `time.sleep_ms`.

## What it forbids

Each is an error of `kavach build`, `kavach run` and `kavach check`, at the line that needs it, with the code `board` (13.6):

- a value it doesn't allow (above), whatever makes it;
- `alloc` and `free` (6.4), which use C's heap;
- `parallel_map` and `on cores` (chapter 9);
- every capability but `Console`, `ask`, and anything else that needs an operating system.

Text given back without a known size is reported on the line of the function that gives it back. The `n` of a `String<max: n>` is known when building, as every number in a type is (2.9): one known only while running is `literal` (13.6), on a board and off one.

```kavach
fn main() {
    let xs = [1, 2, 3]          // allowed: its length is known when building
    xs.push(4)                  // error on a board: a list without a limit known when building needs the heap
    print(xs.len())
}
```

The profile covers every function `main` reaches, the standard library's and other packages' too. A function in another package that needs the heap is reported at the call in this package that reaches it, naming that function.

The check reads the program before any optional pass runs (10.11): an optimization never decides whether a program builds.

## Panics on a board

A panic (5.6) writes `panic: <message>` and `  at <file>:<line>` through the board, then stops the program with code 101 through the board's `halt`. Nothing is unwound or dropped. On an emulator, the code is the emulator's exit code.

## Board packages

A board package is a package with a `[board]` table and C files (10.7). Real boards live in packages of their own; the boards Kavach's tests use are in `tests/boards/`.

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

*Built so far (2026-12-10):* `[build] board`, board packages, `kavach build`, `kavach run` and `kavach check` for a board, and the profile's check (lines that need the heap, functions as values, run-time operations a board doesn't have). On a board: numbers, `Bool`, `Char`, `Ptr` and volatile access, `print` and panics (a template written piece by piece), overflow, contracts and stack overflow; records, tuples, unions and optionals of those and of text, kept by value, as parameters, results, fields, `match` and `==`, printed as 1.11 shows them; and `!` errors of such types, with `try` and `catch`; lists with a limit of numbers, `Bool`s, `Char`s, and of records, tuples, unions and optionals of those (`push`, `pop`, indexes, `len`, `is_full`, `first`, `last`, `get`, `for`, copies, `==`, printing); text literals and `String<max: n>` (written from literals, templates, `+` and `+=`, printed, given to functions and given back, `is_full`, `len`, `is_empty`, `==`, `starts_with`, `ends_with`, `contains`, slices, `for` over `chars()`); `spawn`, `wait` and channels (`put`, `take`, `try_put`, `try_take`, `for`, `close`) on the board's scheduler, with `[build] tasks` and `task_stack`, and the deadlock panic. All on a Cortex-M3 in QEMU (`tests/boards/lm3s6965`). *Not built yet:* `insert`, `remove`, `remove_many` and `swap` of a list; a list inside a record, or given back by a function; a list of text; text's other methods; the check that a channel's end stays in the function that made it; a result or error of more than nine numbers; and other boards.
