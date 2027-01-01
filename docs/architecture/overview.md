# Architecture Overview

How Kavach source code becomes a running program.

## Compiler pipeline

```
 .kav files
     │
     ▼
  lexer ──► parser ──► ast
                        │
                        ▼
                    resolver ......... names, modules, `use`
                        │
                        ▼
                    checker .......... types, capabilities, contracts,
                        │              secrets, ownership
                        ▼
                 driver rewrites ..... operators, indexing, tensors,
                        │              tables, frozen values
          ┌─────────────┴──────────────┐
          ▼                            ▼
       interp                        lower .......... checked program → KIR,
  (kavach run, test)                   │              then passes (KIR → KIR)
                       ┌───────────────┼───────────────┐
                       ▼               ▼               ▼
               backend/cranelift   backend/llvm    backend/wgsl
               in memory, and      optimized       GPU kernels
               when LLVM can't     executables     and shaders
                       │               │
                       └───────┬───────┘
                               ▼
                     link ...... executable  +  runtime/native (linked in)
```

The driver runs the stages from the lexer to the checker, then the rewrites after checking, and stops there: it returns a `Compiled`. `compiler/pipeline` goes on from there: it runs the checkers of tagged literals with the interpreter (spec 10.15), and lowers the program to KIR and chooses a backend when native code is asked for. The CLI, the language server, the AI tools and the tests call the pipeline, not the stages ([decision 0166](../decisions/0166-the-driver-owns-the-pipeline.md)).

| Stage | Folder | Input → Output |
|---|---|---|
| Lexing | `compiler/lexer` | text → tokens |
| Parsing | `compiler/parser` | tokens → syntax tree (`compiler/ast`) |
| Resolving | `compiler/resolver` | syntax tree → every name linked to its definition |
| Checking | `compiler/checker` | resolved tree → the type of every expression and the other facts later stages need, or clear errors |
| Front end | `compiler/driver` | runs the four stages above and the rewrites after checking; reads `kavach.toml` once |
| Interpreting | `compiler/interp` | checked program → a run, for `kavach run` and `kavach test` ([decision 0014](../decisions/0014-development-interpreter.md)) |
| Lowering | `compiler/lower` | checked program → Kavach IR (KIR, `compiler/kir`), then the passes (`compiler/passes`) in the order `compiler/lower/src/passes.rs` sets |
| Code generation | `compiler/backend/cranelift`, `compiler/backend/llvm` | KIR → machine code |
| GPU code | `compiler/backend/wgsl` | the KIR of `gpu fn`s → WGSL kernels and shaders |
| Linking | `compiler/link` | object file + run-time library → executable or shared library |
| Pipeline | `compiler/pipeline` | the stages joined behind one API: settings, checking, literal checks, lowering, choice of backend; what the tools call |

`compiler/kir` depends on no other Kavach crate: the native runtime and the backends use it without the front end ([decision 0164](../decisions/0164-split-kir-and-linking.md)).

### What the checker verifies

The checker is where Kavach's guarantees come from:

1. **Types:** every value has a known type; no null.
2. **Capabilities:** a function only uses what its `uses` clause allows; an agent handler only uses what its `can` clause grants.
3. **Errors:** every possible error is handled or passed on with `try`.
4. **Secrets:** `secret` values never flow into prompts, logs or `print`.
5. **Ownership:** values used across tasks are safe to share; values inside an `arena` don't escape.
6. **Contracts:** proven where possible; otherwise turned into runtime checks.

## Runtime

Code linked into programs, or used by the interpreter. [runtime/README.md](../../runtime/README.md) lists every folder.

| Part | Folder | Job |
|---|---|---|
| Shared core | `runtime/core` | What the interpreter and native code share: JSON, text, `Decimal`, the task scheduler, agents' bookkeeping, the journal of durable handlers |
| Native runtime | `runtime/native` | The run-time library of native programs, linked into every executable ([decision 0016](../decisions/0016-native-runtime-and-executables.md)): heap values and reference counts, printing, panics, tasks, agents' guards; `runtime/native/features` holds its entries for the libraries below |
| One library per feature | `runtime/net`, `gpu`, `window`, `input`, `audio`, `watch`, `image`, `font`, `dialog`, `process`, `matrix`, `tracy`, `unpack` | Networking, the GPU, windows and the other parts of the standard library that need native code, the Tracy profiler's client, and the starter of packed executables; each linked only into programs that use it ([decision 0024](../decisions/0024-pay-only-for-what-you-use.md)) |

`runtime/memory`, `runtime/tasks`, `runtime/agents` and `runtime/durable` are empty: what they were kept for lives in `core/` and `native/`.

## How agent guardrails are enforced

Two layers. Neither one depends on the AI model behaving well.

| Guarantee | Compile time | Run time |
|---|---|---|
| Agent only calls capabilities in `can` | ✅ checker | ✅ capability gate (also checks generated plans) |
| Per-call limits (`amount <= 10_000`) | – | ✅ checked before every call |
| Windowed limits (`sum(amount) <= 50_000 per day`) | – | ✅ counters in the state store |
| Approvals (`approve … when … by …`) | – | ✅ handler pauses (durable) until a person decides |
| Secrets never reach prompts or logs | ✅ checker | ✅ automatic redaction in the audit log |
| Audit trail | – | ✅ every capability call recorded |

## Build modes

| Command | Backend | Contracts checked | Used for |
|---|---|---|---|
| `kavach run` | none: the interpreter (`compiler/interp`) | all | development, instant feedback |
| `kavach run --native` | Cranelift, compiled in memory | all | checking native code quickly |
| `kavach build` | LLVM where it supports the program so far, otherwise Cranelift ([decision 0018](../decisions/0018-llvm-backend-through-llvm-tools.md)); `KAVACH_BACKEND=cranelift` always uses Cranelift | all | executables |
| `kavach build --release` | LLVM | public functions (configurable, spec 7.4) | production |
| `kavach build --target wasm` (not built yet) | LLVM | configurable | browser and edge |

A program built with Cranelift runs as written: loop conversions and fused loops run only in LLVM builds. Its `spawn cores` tasks run on every core, as an LLVM build's do: such a program's code reads its thread's stack limit once in each function and takes objects from its thread's pool through the runtime (`compiler/backend/cranelift/src/stack.rs`).

## Tools on top of the compiler

```
tools/cli ──┐                          ┌─► compiler/driver
tools/lsp ──┼──► compiler/pipeline ────┼─► compiler/interp (literal checks)
tools/ai  ──┘                          └─► compiler/lower ─► backends
```

The CLI, the language server and the AI tooling all go through the same pipeline, so they check and build a program the same way and error messages are identical everywhere ([decision 0166](../decisions/0166-the-driver-owns-the-pipeline.md)). The CLI still runs the checked program in the interpreter itself. How each command works inside is in [commands.md](commands.md), and the ones that find and change code in [code-commands.md](code-commands.md).
