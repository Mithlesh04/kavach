# compiler/

Turns `.kav` source code into native machine code or WASM.

Written in **Rust** ([decision 0004](../docs/decisions/0004-compiler-written-in-rust.md)). Each subfolder becomes one Rust crate named `kavach-<folder>`.

## Pipeline (in order)

| Folder | Job |
|---|---|
| [lexer/](lexer/README.md) | Source text → tokens (spec chapter 1) |
| [parser/](parser/README.md) | Tokens → syntax tree, with recovery so one run reports many mistakes |
| [ast/](ast/README.md) | Syntax tree data types, shared by every later stage |
| [resolver/](resolver/README.md) | Connects names to definitions: `use`, modules, projects and packages (spec chapter 10) |
| [checker/](checker/README.md) | Types, capabilities, contracts, secrets, ownership, agents and GPU code (spec chapters 2–9 and 15) |
| [driver/](driver/README.md) | Runs the front end (lexer to checker, then the rewrites after checking), reads `kavach.toml`, and renders messages |
| [interp/](interp/README.md) | Development interpreter: runs a checked program directly, for `kavach run` and `kavach test` ([decision 0014](../docs/decisions/0014-development-interpreter.md)) |
| [kir/](kir/README.md) | Kavach IR: the program form the passes, the code generators and the native runtime share; depends on no other Kavach crate |
| [lower/](lower/README.md) | Lowering a checked program to KIR, then running the passes in order |
| [passes/](passes/README.md) | The passes over KIR: KIR in, KIR out |
| [backend/cranelift/](backend/cranelift/README.md) | Machine code in memory (`kavach run --native`), and executables when LLVM can't build the program |
| [backend/llvm/](backend/llvm/README.md) | Optimized executables through LLVM's tools, what `kavach build` uses when they are installed ([decision 0018](../docs/decisions/0018-llvm-backend-through-llvm-tools.md)) |
| [backend/wgsl/](backend/wgsl/README.md) | GPU kernels and shaders as WGSL (spec chapter 15) |
| [link/](link/README.md) | Linking an object file with the run-time library into an executable or shared library; Windows resources and app bundles |
| [pipeline/](pipeline/README.md) | The whole pipeline behind one API: settings, checking, literal checks, lowering and the choice of backend; what the CLI, the language server, the AI tools and the tests call ([decision 0166](../docs/decisions/0166-the-driver-owns-the-pipeline.md)) |
| [times/](times/README.md) | The stage timer of `KAVACH_TIMES`, shared by the driver, lowering and the backends |

See [architecture overview](../docs/architecture/overview.md) for how the stages fit together, and the [compiler review](../docs/architecture/compiler-review.md) for what to change next.

**Status:** Phase 1 is done and Phase 2 is under way ([roadmap](../docs/vision/roadmap.md)). The interpreter runs every conformance test. Native code builds and runs every conformance test and example the interpreter runs, matching the interpreter's output, exit code and panic line with no memory leaks (`tools/cli/tests/native.rs`). All crates are members of the workspace in the root `Cargo.toml`.
