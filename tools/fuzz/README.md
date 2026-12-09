# tools/fuzz (`kavach-fuzz`)

Differential fuzzing of Kavach's three engines: the interpreter, Cranelift and LLVM (Phase 2, "Security, proven, not promised", in the [to-do](../../docs/vision/todo.md)). It is for the Kavach repository only, not a command of `kavach`.

It generates small, well-typed programs from the language's types, the way Csmith does for C: functions over `Int`, `Int8`, `Int32`, `UInt8`, `Float`, `Bool`, `String` and `[Int]`, with the operators, conversions and methods that overflow or panic near the edges of their types, `if` and `match` values, templates, lambdas, `for` and `while` loops, `break`, `continue` and early `return`. Every program ends: a function calls only the functions before it, loops run over short known ranges, and a cost budget keeps each run short. The same seed always gives the same program.

Each program runs with `kavach run`, and as executables built by `kavach build` with `KAVACH_BACKEND=cranelift` and with LLVM. The output, the exit code and the panic's message and line must be the same in all three, as in the native suite (`tools/cli/tests/native.rs`). A program whose runs differ, or whose build crashes, is kept in `<out>/found/`, with a smaller program that still differs the same way.

```
cargo build -p kavach-cli -p kavach-fuzz
target/debug/kavach-fuzz run --seed 7 --minutes 60 --jobs 32 --out fuzz-out
target/debug/kavach-fuzz gen 7 1234          # case 1234 of seed 7
target/debug/kavach-fuzz check case.kav      # one program, three engines
target/debug/kavach-fuzz shrink case.kav     # and its smaller form
```

`run` takes `--cases N` or `--minutes N`, `--jobs N` (all cores by default) and `--kavach PATH` (by default, the `kavach` beside `kavach-fuzz`). It prints how many cases were the same, how many differ, and why the rest weren't compared: refused by the checker, not supported by native code yet, or out of time (60 seconds an engine). LLVM leaving a program to Cranelift counts as not supported. Exit code 1 means something differs.

A difference found becomes a conformance test with its fix, or a to-do line when the fix is large (AGENTS.md section 5).

| File | Job |
|---|---|
| `src/main.rs` | The commands, the workers and the summary |
| `src/program.rs` | Programs, functions and statements; the cost budget |
| `src/expr.rs` | Expressions of a given type |
| `src/engines.rs` | Running the three engines with a time limit, and comparing them |
| `src/shrink.rs` | Making a program that differs smaller |
| `src/rng.rs` | The seeded generator |
| `src/tests.rs` | The generator's own tests: same seed, same program; the programs pass the checker |
