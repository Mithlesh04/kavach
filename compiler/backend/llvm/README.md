# compiler/backend/llvm (`kavach-backend-llvm`)

Compiles KIR to optimized machine code through LLVM ([decision 0018](../../../docs/decisions/0018-llvm-backend-through-llvm-tools.md)): it writes the program as LLVM IR text, runs `opt -O3` and `llc` from rustup's `llvm-tools` component, and links the object file with the run-time library through [`link`](../../link/README.md), as the [Cranelift backend](../cranelift/README.md) does.

`kavach build` uses it when LLVM's tools are installed (`rustup component add llvm-tools`) and the program uses only what this backend supports so far; otherwise it builds with Cranelift. `KAVACH_BACKEND=cranelift` forces Cranelift; `KAVACH_LLVM_BIN` points at another LLVM's `bin` folder.

**Supported now:** every type and every expression the Cranelift backend compiles: numbers, text, lists (flat lists of records and lists of text too), maps, sets, records, tuples, unions, optionals, decimals, `Shared`, regular expressions, closures, functions that can fail (`try`, `catch`, `fail`, `context`), top-level code, every built-in method through the runtime, and every run-time check of spec 5.6. Every conformance test and example builds with it. `KAVACH_LLVM_IR=1` prints the IR, or why a program isn't supported.

The generated code calls the same runtime functions and reads the same object layout as the Cranelift backend, so the two behave the same; the conformance cross-check builds every program with `kavach build` and compares it with the interpreter. Every local is a stack slot that LLVM turns into a register. Calls between Kavach functions are `notail`, so running out of stack stays a panic.

| File | Contents |
|---|---|
| `src/lib.rs` | `build`: finding the tools, `opt`, `llc`, linking |
| `src/parts.rs` | A large program in parts of about the same size, which `opt` and `llc` take at the same time: each part defines its share of the functions, declares the others and copies the small ones, so LLVM still inlines them |
| `src/check.rs` | What is supported so far |
| `src/columns.rs` | Lists of `Columns` records, each field in a column: item views with a stride, one field stored alone (spec 2.26) |
| `src/module.rs` | Declarations, text constants, the C `main` |
| `src/func.rs` | One function: stack slots, blocks, runtime calls, the stack check, returns |
| `src/debug.rs` | Line tables for profilers and debuggers (spec 10.5, decision 0213): lines marked while writing, then a subprogram per function and a location on every instruction, which LLVM writes as DWARF or CodeView |
| `src/call_places.rs`, `src/call_places/lines.rs` | The table of the program's calls, for the list a panic prints (spec 5.6, decision 0293): read from the object file LLVM wrote, its code for the calls and its DWARF for their lines and the calls LLVM inlined, and linked beside it |
| `src/unwind.rs` | A panic frees what its task held (decision 0160): calls become `invoke`s whose unwind edge releases the function's heap locals |
| `src/leave.rs` | Leaving a function: releasing its heap locals, through one exit block once its returns have written many releases, and kept in memory, side by side, in a big function, so LLVM stays fast |
| `src/assign.rs` | Assignment to a local, changed in place where it can be |
| `src/expr.rs` | Expressions |
| `src/assign.rs` | `local = value`: a change to the local it changes (a push, an item or a field set) takes its reference, so an unshared value changes in place |
| `src/branches.rs` | Expressions that branch: `if`/`else`, `fallback` and the short-circuit `and`/`or`, each merged through a stack slot |
| `src/json.rs` | Reading a `Json` with a constant key: `j["key"]` and `j["key"].int() ?? 0`, read in place (decision 0082) |
| `src/inout.rs` | The `inout` values a call leaves for its caller: a store into and a load from the thread's `@kv_tls_inout` slots, no runtime call (S11) |
| `src/calls.rs` | Calls of program functions and through function values: a closure's function borrows its closure (`kavach_kir::borrows`) |
| `src/stmt.rs` | Statements and loops (with one bounds check per loop where it can) |
| `src/stmt/raw.rs` | Which loop bodies allow raw stores and hoisted pushes: the only-use analyses and the straight-line rule |
| `src/ops.rs` | Arithmetic and conversions with their run-time checks |
| `src/pointers.rs` | Reads and writes through a `Ptr` (spec 6.4): one load or store |
| `src/heap.rs` | Reference counting, places, packing values into slots, runtime calls |
| `src/lists.rs` | Lists: bounds checks, steady buffers in loops, items (one byte per byte for one-byte types), pushes, prefetching |
| `src/bytes.rs` | `b[i]` on `Bytes` (spec 2.13): the address and length from two runtime functions LLVM may move out of a loop, a bounds check and one load |
| `src/maps.rs` | Reading a map in place: `m[k] ?? d` for integer keys, `m[k]` and `m[k] ?? d` for text keys, with no call through the runtime's generic entry |
| `src/records.rs` | Records, tuples and flat lists of them |
| `src/data.rs` | Optionals, unions, errors as values (`try`, `fail`), decimals, closures |
| `src/text.rs` | Text, interpolation, operators on heap values, lists of text |
| `src/text_views.rs` | A `for` variable over a list of text kept as a view of each item, not a text object made for every item |
| `src/library.rs` | A shared library from LLVM-optimized code (decision 0026): the same export shims as the Cranelift backend, written as LLVM IR |
