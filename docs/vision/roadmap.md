# Roadmap

Each phase ends with a clear **exit test**. We move on only when it passes. No dates are promised until Phase 1 is underway.

## Phase 0: Design

- Language spec v0.1 ([docs/spec](../spec/README.md))
- Example programs that read well on paper ([examples](../../examples/README.md))
- Decision records for every major choice
- Feedback from 20 to 30 target developers on the spec and examples (GitHub issue forms: first impression, spec feedback, use case)
- Conformance tests for chapters 1–7, written against the spec
- VS Code syntax highlighting, so examples are easy to read

**Exit test:** target developers read the refund-bot example and say "I would try this."

## Phase 1: Core language ("Hello, Kavach")

**Status (2026-10-31): the exit test passes.** Examples 01–04 run and pass `kavach test` with no hand-written test files, and the conformance tests for chapters 1–7 (and the rest of what is built: modules, generated tests, limits, capabilities, the standard library) pass on Windows and Linux (x86-64). Programs run with the development interpreter ([decision 0014](../decisions/0014-development-interpreter.md)) and compile to native code: every conformance test and example builds natively, through LLVM for `kavach build` ([decision 0018](../decisions/0018-llvm-backend-through-llvm-tools.md)) and Cranelift for `kavach run --native`, checked against the interpreter and for leaks. Native code is faster than C++ on every benchmark but one, where it is level ([results](../../benchmarks/loops/README.md#results)). The standard library's parts that need no operating system are written in Kavach (`std.text`, `std.collections`, `std.math`, `std.json`, `std.fs`'s `FsError`), so **every item of Phase 1 is done**. Scoped `Fs` values moved to Phase 2, with the other file work.

- Compiler: lexer, parser, resolver, type checker, Cranelift and LLVM backends
- Built-in capabilities (`Console`, `Fs`, `Net`, …) checked at compile time
- Errors, contracts (runtime checks), automatic memory
- Generated testing: `example` clauses, inputs generated from types and contracts, shrinking, found cases, crash fix suggestions
- File length limits (`[limits]`)
- Token-saving tools for AI: `kavach outline`, `kavach query`, `--format json` messages (spec 13)
- Standard library: `core`, `collections`, `text`, `math`, `time`, `io`, `test`, `regex`, `json`; files with atomic writes; CLI arguments parsed into records ([platform](platform.md))
- CLI: `kavach new | run | build | test | fmt`
- Platforms: Linux and Windows (x86-64)

**Exit test:** examples 01–04 run and pass `kavach test` with no hand-written test files; conformance tests for chapters 1–7 pass.

## v1.0: Stability promise

- Spec frozen for edition 1; backward compatibility promise from here on
- Changes after this only through [editions](../spec/10-modules-and-packages/08-editions.md)

**What 1.0 covers** (a maintainer, 2026-12-16): the language, the standard library and the tools of Phase 1, and what Phase 2 has built by then (agents, capabilities, async I/O, C interop, the editor tools, GPU compute, boards), on Windows and Linux (x86-64). A maintainer chose to release it on 2026-12-16, before the [to-do](todo.md#now-one-queue-in-this-order)'s queue is done: the rest of the queue comes in 1.x. [What 1.0 is, and what it isn't](version-1.md) says what that means for you. What is left of Phase 2 with its exit test, the speed targets, the package registry, macOS and the rest of Phases 3 and 4 belong to version 2.0.

## Phase 2: Agents (the "wow" release)

**Status (2026-11-01), the phase under way now:** agents work end to end, in the interpreter and in native code: capabilities, `can`, `limit`, `approve`, `ask<T>` with `std.ai`, the modes, `--dry-run`, the audit log, secrets, and limit totals kept across restarts ([refund example](../../examples/05-refund-bot/README.md)). Durable handlers work in both too: a journal, and events a crash cut short finish when the agent starts again ([decision 0025](../decisions/0025-agents-resume-by-replaying-a-journal.md)). Approvals wait across restarts, answered with `kavach approve` or in code ([decision 0072](../decisions/0072-approvals-that-wait-across-restarts.md), spec 8.3).

- `capability`, `agent`, `limit`, `approve`, `ask<T>`
- Agent modes `observe | suggest | enforce`, `--dry-run`, audit log, secrets
- Durable execution, so a handler can pause for a human approval and resume
- Automatic capability fakes and agent exploration in `kavach test`
- `std.json`, `std.net` (TCP, UDP, HTTP/1.1–3, TLS by default), `std.ai`
- `std.log`: structured logs as records, OpenTelemetry export
- Async I/O: io_uring, IOCP and kqueue under the task scheduler
- C interop
- Language server + VS Code extension
- AI tooling ([spec 13](../spec/13-ai-tooling/README.md)): `kavach context`, MCP server, `llms.txt`, errors with fixes, the index
- Browser playground on the docs site (https://kavachlang.com/)
- Concurrency complete: tasks, channels, `Shared<T>` (moved from Phase 3, a maintainer, 2026-12-06)
- GPU compute (`gpu fn`, typed pipelines); `no_heap` embedded profile (moved from Phase 3, a maintainer, 2026-12-06)

**Exit test:** a developer who has never seen Kavach builds a guarded agent in under 30 minutes. We run one agent of our own in production.

## Phase 3: Production

- LLVM backend for optimized release builds
- Python and JavaScript interop
- Package manager and registry
- Kavach Link: typed, encrypted service-to-service protocol over QUIC; `std.process`
- Large codebases: workspaces, `--changed` builds and tests, `[architecture]` rules (**done 2026-12-31**, spec 12.4), `kavach api check` (**done 2026-12-31**, spec 12.5), `deprecated … fix`
- Test report with weak spots, `kavach test --suggest`, `kavach audit --panics` (built)
- `kavach edit` and `rename` (**done 2026-12-31**, spec 13.5); the token benchmark published (spec 13.10)
- Basic static checking of contracts
- Public benchmarks against C#, Go, Rust, Python
- Operating system APIs behind capabilities (clipboard, notifications, signals, services) and device access (USB, serial, GPIO, I2C, SPI)
- macOS, ARM64

**Exit test:** at least 3 outside companies run Kavach in production.

## Phase 4: Reach

- WASM target (browser and edge)
- User interfaces on the web and mobile: the native parts UI frameworks need there (windows, input, drawing, fonts); the frameworks themselves are packages ([decision 0191](../decisions/0191-ui-frameworks-as-packages.md))
- Android (NDK), iOS, RISC-V
- Kernels and bare metal: a freestanding profile, interrupt handlers, inline assembly, drivers and kernel modules
- Generated plans: agents emit Kavach code that is verified before it runs
- Static contract proving (SMT solver) for critical code
- Security audit by an outside firm

## v2.0: Fast everywhere

What is left of Phase 2, Phases 3 and 4, the speed targets ([to-do](todo.md#for-version-20-phase-2-speed-then-phases-3-and-4)), and governance by an independent foundation (a maintainer, 2026-12-16). Work on them starts after 1.0. What they add fits the promise of 1.0, or comes through an [edition](../spec/10-modules-and-packages/08-editions.md).
