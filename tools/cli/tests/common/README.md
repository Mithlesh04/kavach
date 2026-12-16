# Shared test code

Code several test targets in `tools/cli/tests/` use, through `mod common;`. It is no test target of its own.

| File | What it holds |
|---|---|
| `board_programs.rs` | For `boards.rs`, through `#[path]`: more programs run on the test board, with what each prints |
| `number_tables.rs` | For `number_pairs.rs` and `number_advice.rs`, through `#[path]`: the tables read from spec 2.1, the operands, and the value each operation gives |
| `certs.rs` | For the TLS and HTTP targets (`tls.rs`, `http_client.rs`, `http3_limits.rs`, `http3_serving.rs`), through `#[path]`: a certificate authority and a server and a client certificate made with `openssl`, and a program run with them, interpreted and natively |
| `programs.rs` | For the targets that run many programs natively (`native.rs`, `passes_off.rs`, `backends.rs`), through `#[path]`: finding the programs, which of them run (`runnable`), their `// args:`, a panic's first line, choosing a part of them (`part`, `chosen`), and checking them several at once (`KAVACH_TEST_WORKERS`) |
| `projects.rs` | For `layout.rs`, `layout_rules.rs` and `length_limits.rs`, through `#[path]`: a small project written in a given layout, in a folder with spaces in its name |
| `gpu.rs` | For the GPU targets (`gpu.rs`, `gpu_kept.rs`, `gpu_slices.rs`, `gpu_tables.rs`, `gpu_streams.rs`, `gpu_passes.rs`, `gpu_conformance.rs`), through `#[path]`: `checked` fails a run whose GPU work went to the CPU with `KAVACH_GPU=on` or `check` (spec 15.2) |
| `mod.rs` | `interpret`: the interpreter's run of a test program, in a `kavach run` child when it starts itself again or reads standard input; `Running`: names a program still running after a minute, so a run of many programs that hangs says which one |
