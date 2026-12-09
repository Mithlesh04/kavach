# tests/boards/

Board packages for Kavach's own tests (spec [10.19](../../docs/spec/10-modules-and-packages/19-boards.md), [decision 0222](../../docs/decisions/0222-embedded-no-heap.md)). Real boards live in packages of their own; these exist so the tests can build programs for a board and run them in QEMU. `tools/cli/tests/boards.rs` uses them.

| Folder | Board |
|---|---|
| [lm3s6965/](lm3s6965/README.md) | QEMU's `lm3s6965evb`: a Cortex-M3 (`thumbv7m-none-eabi`), output on UART0, the exit code through semihosting |
