# compiler/pipeline (`kavach-pipeline`)

The whole compiler pipeline behind one API ([decision 0166](../../docs/decisions/0166-the-driver-owns-the-pipeline.md)). The CLI, the language server, the AI tools and the test harnesses call it, so each of them checks and builds a program the same way:

```text
options ─► check (driver's front end, then literal checks) ─► lower (KIR, passes, GPU kernels) ─► build / build_library / run
```

It sits above the crates it joins: the driver, the interpreter (which runs the checkers of tagged literals and models, spec 10.15 and 8.4), lowering and the backends. None of them can call the others, so the steps meet here.

| Function | What it does | Called by |
|---|---|---|
| `options(path)` | The settings from the nearest `kavach.toml` (spec 10.4) | the language server, the conformance runner, `kavach add` |
| `check_file(path, library)` | What `kavach check` does: dependencies fetched, `kavach.toml` and the app's settings read (`app_info`), then `check` | `kavach check`, `run`, `test`, `build`, `outline`, `context`; `kavach mcp` |
| `app_info(file)` | The app's settings with their defaults, and its icon, checked as every system needs them (spec 10.17) | `check_file`, `kavach build` |
| `check(path, text, options)` | The program `path` belongs to (its project's files, or the one text), then `check_sources` | the conformance runner, the native test harnesses |
| `check_sources(sources, options)` | The driver's front end, then each tagged literal and model checked, when nothing failed before | `check`, the language server, `kavach test`'s native tests |
| `lower(c, exports)` | KIR, its passes run, and the GPU `map` kernels written: what every backend builds | `kavach build`, `build --lib`, `run --native`, `kavach check`'s GPU notes, native tests |
| `build(program, out, exe)` | An executable: LLVM when it can, Cranelift otherwise (`KAVACH_BACKEND=cranelift`: Cranelift only) | `kavach build`, `kavach test`'s native tests |
| `build_library(...)` | A shared library: LLVM when it can, Cranelift otherwise | `kavach build --lib` |
| `run(program, args)` | Cranelift into memory, run | `kavach run --native` |
| `cranelift_only()` | Reads `KAVACH_BACKEND`, the one place it is read | `build`, `kavach build`'s version line |
| `give_shaders(c, every_fn)` | The interpreter given the WGSL of the program's GPU pipelines (spec 15.3) | `kavach run`, `kavach test` |

What stays outside on purpose: the browser playground uses the driver alone (it can't link the interpreter or the backends); the AI index (`tools/ai/src/store.rs`) and `kavach add`'s capability list need only names and types, so they run the driver's front end without the literal checks; unit tests of single pieces call `kavach_driver::compile`.

| File | Job |
|---|---|
| `src/lib.rs` | `options`, `check_file`, `check`, `check_sources` |
| `src/app.rs` | `app_info`: the app's settings and icon, checked by every command that reads the project, a wrong one with its line in `kavach.toml` (spec 10.17) |
| `src/native.rs` | `lower`, `build`, `build_library`, `run`, `cranelift_only`, `give_shaders` |
