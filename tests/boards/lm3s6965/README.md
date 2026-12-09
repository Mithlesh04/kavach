# tests/boards/lm3s6965/

A board package for QEMU's `lm3s6965evb`, a Cortex-M3 with 256 KB of flash and 64 KB of RAM (spec [10.19](../../../docs/spec/10-modules-and-packages/19-boards.md)). Kavach's tests build programs for it and run them with `qemu-system-arm`.

| File | Job |
|---|---|
| `src/lib.kav` | The Kavach side: the address of UART0's data register |
| `kavach.toml` | The `[board]` table: target, processor, linker script and the QEMU command |
| `link.ld` | Flash and RAM, the vector table first, the main stack at the top of RAM with `_kv_stack_limit` 1 KB above its bottom |
| `c/startup.c` | The vector table and reset handler, `kv_board_write` (UART0) and `kv_board_halt` (semihosting's exit, with the code) |
