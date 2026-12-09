# runtime/bare/

The run-time library of programs built for a board (`kavach-runtime-bare`, spec [10.19](../../docs/spec/10-modules-and-packages/19-boards.md), [decision 0222](../../docs/decisions/0222-embedded-no-heap.md)). It has no `std`, no heap and no operating system: it prints and panics through the board's `kv_board_write` and `kv_board_halt`. A board build links it as a static library made for the board's processor:

```
cargo rustc -p kavach-runtime-bare --release --target thumbv7m-none-eabi --crate-type staticlib
```

On the development machine it is an ordinary library that only its tests use: they check that a board prints numbers and messages as every other system does.

| File | Job |
|---|---|
| `Cargo.toml` | The crate; `runtime/core` and `compiler/kir` only for its tests |
| `src/lib.rs` | The crate's rules (`no_std` on a board, where `unsafe` is allowed) and its panic handler |
| `src/show.rs` | Numbers, overflow and index messages and file lines as text, in a buffer on the stack |
| `src/show/tests.rs` | The same text as `runtime/core` and the compiler's type names give |
| `src/tasks.rs` | The scheduler of a board's tasks: slots on the program's task stacks, the line of tasks waiting their turn, waits for tasks and channels, and the stack switch (Cortex-M assembly) |
| `src/exports.rs` | The functions native code calls (`kv_print_*`, `kv_panic`, `kv_overflow`, …) and the board's two C functions |
