# 0166. One API owns the whole pipeline

- **Status:** Accepted (compiler architecture is among a maintainer's priorities)
- **Date:** 2026-12-02
- **Changes:** new crate `compiler/pipeline`; `compiler/driver`, `tools/cli`, `tools/lsp`, `tools/ai` and the CLI's test harnesses. Rewrite R5 of the [compiler review](../architecture/compiler-review.md#rewrites-worth-a-decision-record)

## Context

The driver runs only the front end. Everything after it was put together by each caller:

- reading `kavach.toml` into options, and choosing between a project's files and one file;
- running the checkers of tagged literals and models (spec 10.15, 8.4) in the interpreter, when the front end found no error;
- lowering to KIR, writing the GPU kernels, and choosing LLVM or Cranelift (`KAVACH_BACKEND`).

The CLI, `kavach mcp`, the language server, the conformance runner, the native test harnesses and `kavach test`'s native tests each did some of these steps, in five places. They could drift apart.

The driver can't own these steps itself: lowering and the interpreter depend on the driver, so the driver can't call them.

## Decision

1. A crate above them, **`kavach-pipeline`** (`compiler/pipeline`), joins the steps behind one API: `options`, `check_file`, `check`, `check_sources` (the front end, then the literal checks), `lower` (KIR, the passes, the GPU kernels), `build`, `build_library` and `run` (the choice of backend), and `give_shaders`.
2. The CLI, the language server, `kavach mcp` and the test harnesses call it. The CLI no longer depends on lowering or any backend.
3. `KAVACH_BACKEND` is read in one place (`cranelift_only`). `kavach build` takes the NaN watch from the checked program instead of reading `kavach.toml` again, and `kavach build --lib` takes the package's name from it the same way.
4. The driver keeps the front end. `Source::single` makes the one source of a single file, for the driver's `compile` and the pipeline alike.

Nothing behaves differently: same outputs, same messages, same settings.

## Consequences

- A new step after checking (a desugaring, a cache) goes in one place, and every tool gets it.
- The language server and the AI tools now depend on the backends through the pipeline: their own test builds compile Cranelift and the runtime, which the CLI built anyway.
- On purpose, these still call the driver directly: the browser playground (it can't link the interpreter or the backends); the AI index and `kavach add`'s capability list (they need names and types, not the literal checks, which run Kavach code); the language server's quick check of one file, which runs the front end on light sources and falls back to the whole check when it would need the literal checks; and unit tests of single pieces.
- `KAVACH_PASSES` was already read once, in `kavach_lower::lower_with`; it stays there.

## Alternatives considered

- **Move lowering and the interpreter's literal checks into the driver.** The driver would depend on the runtime and the backends, and every crate below would have to move up. Much larger, for the same result.
- **Rename the driver and make a new `kavach-driver` on top.** Every crate that names `kavach_driver::Compiled` (lowering, the interpreter, the backends' tests) would change, for a name.
- **Two crates, checking apart from building**, so the language server doesn't depend on the backends. Two APIs for one pipeline; the cost they save is build time already paid by the CLI.
