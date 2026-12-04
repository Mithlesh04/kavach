# tools/playground/ — the docs site's playground engine

A small binary with two modes, one file for the page to download.

- **Check** ([decision 0078](../../docs/decisions/0078-browser-playground.md)),
  with no arguments: it reads a Kavach program on standard input, checks
  it with `kavach-driver` (the same pipeline every tool uses), and writes
  the messages as JSON on standard output — severity, byte range, text,
  and the full rendering the CLI would print.
- **Run** ([decision 0170](../../docs/decisions/0170-editable-playground.md)),
  `run <file>`: it runs the program in `<file>` with the interpreter, as
  `kavach run` does. The program's output goes to standard output as it
  is written; compile errors, panics and refusals go to standard error,
  as `kavach run` prints them; the exit code is `kavach run`'s. In the
  browser the page passes `["engine", "run", "playground.kav"]`, the file
  is in the shim's folder in memory (`/`, fd 3), and standard input is
  the Input box's text.

| File | What it is |
|---|---|
| [src/main.rs](src/main.rs) | The engine's start, and check mode: read, check, answer in JSON |
| [src/run.rs](src/run.rs) | Run mode |
| [build.rs](build.rs) | In WebAssembly, the memory's limit (512 MB) and the stack (16 MB) |

The interpreter is built without its `system` feature: windows, input,
sound, file watching, dialogs, GPUs, other programs, sockets and threads.
A call to one fails with the spec's `Unavailable` error where there is
one (`window.open`, `gpu.canvas`, `audio.play`), or stops the run with
`the playground can't use Net here: run this program with kavach run`;
`spawn`, `parallel_map`, `on threads` and `time.after` stop it the same
way. It is a machine with no GPU: `gpu fn`s and `map`s run on the CPU,
`gpu.devices()` is empty, and drawing is `Unavailable`. `std.random`,
`std.crypto` and zstd are refused too, as `ring` and zstd need a C
compiler for WebAssembly (a `random.seeded` block still works). `ask<T>`
reads its first model's request as `kavach run` does before sending it,
failing as it would on a bad one, then gives a generated answer, marked
`[dry run]` on standard error; `ai.count` counts nothing, as in a dry
run. Files, the clock and `sleep` work through WASI, which the page's
shim answers.

The docs site builds it for the browser and runs one fresh instance per
check:

```
rustup target add wasm32-wasip1
cargo build -p kavach-playground --release --target wasm32-wasip1
```

Natively it works the same (`cargo test -p kavach-playground`, or
`kavach-playground run hello.kav`), so its tests need no browser. A
workspace build turns the interpreter's `system` feature on for every
crate, so there the engine runs everything `kavach run` runs; its tests
check both.
