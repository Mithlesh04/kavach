# compiler/kir (`kavach-kir`)

KIR, the Kavach IR: a small, typed, structured form of a checked program, between the checker and the code generators. [`lower/`](../lower/README.md) makes it, [`passes/`](../passes/README.md) improve it, and the backends and the native runtime read it.

This crate holds only what they share: the KIR types, `RtOp`, `Shape`, how lists and C structs are laid out, and how to look through a program. It depends on no other Kavach crate, so a change to the front end, lowering or the passes doesn't rebuild the runtime ([decision 0164](../../docs/decisions/0164-split-kir-and-linking.md)).

| File | Job |
|---|---|
| `src/ir.rs` | The KIR types |
| `src/shape.rs` | The layout of heap values (`Shape`), by `TypeId` |
| `src/lib.rs` | The crate: its modules, the table of `std.crypto`'s functions, and the system libraries a program links |
| `src/list_layout.rs` | How a list lays out its items: flat records and tuples, packed small numbers, text in two words |
| `src/c_abi.rs` | How this machine's C passes a `struct` by value (Windows x64, x86-64 System V), and the descriptor the backends follow; `src/c_abi/tests.rs` checks the ABI documents' examples |
| `build.rs` | Makes `RtOp`, `RtOp::ALL` and the built-in catalog from the op lists in `src/rt_op/ops/` |
| `build/catalog.rs` | Reads the catalog's lines, the built-in methods under each op, for `build.rs` |
| `src/catalog.rs` | The built-in catalog (decision 0168): each built-in method's receiver, signature, op and whether it changes its receiver (`changes`), and the standard library's constants (`math.pi`), which the checker, lowering and the interpreter read |
| `src/rt_op.rs` | Built-in operations the runtime carries out (`RtOp`), as `build.rs` makes them |
| [`src/rt_op/ops/`](src/rt_op/ops/README.md) | The ops, one list per family: an op's code is its place in them |
| `src/rt_op/codes.rs` | The fingerprint of the op codes, and the code of each op |
| `src/rt_op/groups.rs` | What each op is like: whether it changes its receiver or can fail, and which runtime entry carries out its group |
| `src/rt_op/never_panic.rs` | The runtime calls and ops that never panic, which native code calls with no unwind edge (decision 0160) |
| `src/borrows.rs` | A closure's function borrows its closure, and the captures it never changes: which functions and locals, for both backends |
| `src/inlined.rs` | Lines of inlined code (decision 0293): the number a line gets when its code is copied into a caller, and the line and call it stands for |
| `src/walk.rs` | Looking through KIR: whether any expression in a block matches a test |
| `src/encode.rs` | The shape table as text, carried inside executables |
