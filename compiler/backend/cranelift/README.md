# compiler/backend/cranelift (`kavach-backend-cranelift`)

Compiles KIR to machine code with [Cranelift](https://cranelift.dev) 0.125 (the newest version that supports Rust 1.88), two ways:

- `kavach run --native file.kav`: compiled in memory and run (JIT).
- `kavach build file.kav`: written to an object file and linked with the run-time library into an executable ([decision 0016](../../../docs/decisions/0016-native-runtime-and-executables.md)) by [`link`](../../link/README.md).

Both share one code generator. The run-time library that native code calls (heap values, printing, panics) is [runtime/native](../../../runtime/native/README.md).

Native code must behave exactly like the interpreter, and like the code LLVM builds ([tools/cli/tests/backends.rs](../../../tools/cli/tests/backends.rs), which lists every known difference). [tools/cli/tests/native.rs](../../../tools/cli/tests/native.rs) runs every conformance test and example that KIR supports all three ways (interpreter, in memory, built executable) and compares output, exit code and panic message.

Heap values (text, decimals, lists, tuples, records, unions, optionals, errors) are reference-counted objects with copy-on-write, so values never alias (spec 6.1). Every expression yields an owned reference; reading a variable takes a new one, storing releases the old value, and a function releases its locals when it returns. With `KAVACH_CHECK_LEAKS=1`, a run reports any object left unfreed, and the cross-check requires zero for every program.

The run-time checks of spec 5.6 are compiled in: overflow-checked integer arithmetic for every integer size, division by zero, `MIN / -1`, and a stack check before each call, so a stack overflow panics at the line of the call. Panics print the same message, line and calls as the interpreter and exit with 101; one that stops a task frees what its calls held, as the system unwinds them (macOS: not yet).

A function that can fail (`! E`) returns its error after its value: a pointer that is 0 on success. `fail` releases the locals and returns that pointer. Errors are heap objects that know their own type, so `! Error` can hold any of them; `context` wraps one. When `main` returns an error, the run prints `error: …` and exits with 1 (spec 5.5).

Changing a list or record held in a variable (`items.push(x)`, `p.x = 1`) moves the variable's reference into the change, so an unshared value is changed in place, not copied.

A function value is a closure object whose first slot is the function's address; calling it is an indirect call that passes the closure as the first argument. A variable's last read (`Move` in KIR) hands its value over without touching its reference count.

Text constants are placed in the module's data, never as addresses from the compiler process, so the same code works in memory and in executables.

| File | Job |
|---|---|
| `src/lib.rs` | `run` (JIT), the target machine, compiling every function |
| `src/object.rs` | `build`: the object file and its C `main` |
| `src/unwind.rs` | The object file's unwind tables: `.eh_frame` on Linux (through `gimli`, [decision 0074](../../../docs/decisions/0074-gimli-for-unwind-tables.md)), `.pdata` and `.xdata` on Windows (decision 0065, step 1), with the handler that frees what a frame held |
| `src/library.rs` | `build_library` (`kavach build --lib`, decision 0026): an exported C function in front of each export (turning C text into Kavach text and back, errors into numbers), `<package>_free`, `<package>_last_error`, then a shared library |
| `src/library_guard.rs` | An export that can fail runs its function through the runtime's `kv_lib_guard`, so a panic in it is an error to C (decision 0221) |
| `src/abi.rs` | Machine types, signatures, the runtime functions native code imports |
| `src/op_entries.rs` | The runtime's op entries (`kv_rt`, `kv_rt_window`, …), which share one signature |
| `src/codegen.rs` | Functions, statements, control flow, `print`, contracts, text constants |
| `src/errors.rs` | Calls that can fail, `fail`, and in-place changes to variables |
| `src/loops.rs` | `for` over ranges and lists |
| `src/fallback.rs` | A fused chain's fast block, whose failed checks go to its slow block instead of panicking (spec 6.1, `kavach_passes::fuse`) |
| `src/calls.rs` | Calls of program functions and through function values: a closure's function borrows its closure (`kavach_kir::borrows`) |
| `src/cleanup.rs` | A panic frees what its task held (decision 0160): each heap value a function holds is kept in its frame too, where its unwind tables say; and where each call returns to and its line, for the calls a panic lists (decision 0293) |
| `src/data.rs` | Heap values: text, lists, records, optionals; values as 64-bit slots |
| `src/bytes.rs` | `b[i]` on `Bytes` (spec 2.13): the address and length from the runtime, a bounds check and one load |
| `src/maps.rs` | `m[k] ?? d` on a map with text keys and plain values, read in place as the LLVM backend does |
| `src/ops.rs` | Operators and conversions, with overflow and division checks |
| `src/pointers.rs` | Reads and writes through a `Ptr` (spec 6.4): one load or store |
| `src/inline.rs` | Heap access in generated code: reference counts, items, fields, `push`, in-place changes |
| `src/hot.rs` | `kavach run --hot --native` (spec 10.5, decision 0211): each generation of the program in a JIT module of its own, its calls of program functions through a table, and a change swapped in by pointing every table at the new code; `src/hot/tests.rs` swaps a function while a loop calls it |
| `src/jit_unwind.rs` | Unwind tables for code the JIT makes (decision 0065, step 3), registered by the runtime once the code is placed |
| `src/winx64.rs` | A function's Windows unwind codes, written from Cranelift's description of its prologue, because Cranelift's own encoder puts saved registers in the wrong slots; `src/winx64/tests.rs` undoes them as Windows does |
| `src/c_calls.rs` | Calls into C beyond Cranelift's plain calls (spec 10.7): through an address, for a library loaded while running; with records by value (`RtOp::CallC`), stack copies and hidden result pointers; and of functions ending in `...`, with a signature for each call, on x86-64 System V a thunk that sets `al` and jumps to the function, on Windows a `double` among the extra arguments in an integer register |
| `src/places.rs` | Places: values read where they are, without a reference, including a field of the closure a closure's function borrows |
| `src/alloc.rs` | Small records, tuples and union values taken from the runtime's object pool, without a call (through the runtime, whose pool is per thread, in a program with `spawn cores`) |
| `src/locals.rs` | Where locals are kept: as Cranelift's variables, or on the stack the heap locals of a function with very many, which would pass the number of values Cranelift can hold |
| `src/stack.rs` | The stack check before each call (spec 3.8): the runtime's one limit while tasks take turns, or each thread's, read once on entry, in a program with `spawn cores` (spec 9.8) |
| `src/text_lists.rs` | Lists of text: items through the runtime, the length of short ASCII text read from the item's tag |
| `src/flat.rs` | Flat lists of plain records: fields read and written in the list's buffer ([design](../../../docs/architecture/flat-lists.md)) |
| `src/columns.rs` | Lists of `Columns` records, each field in a column: item views with a stride (spec 2.26) |

Windows and Linux (x86-64) are tested; macOS is not yet.

Next: a bundled linker, and fewer reference-count calls for values that never leave a function.
