# 0178. `run_entry` is an `unsafe fn`, with one `unsafe` block in the Cranelift JIT

- **Status:** Accepted (a maintainer, 2026-12-06)
- **Date:** 2026-12-06

## Context

`run_entry` in `runtime/native/src/lib.rs` runs a compiled program: it calls the entry pointer it is given. Any other pointer is undefined behaviour. Yet it was a safe `pub fn`, so safe Rust in any crate that links the runtime could call it with a wrong pointer.

The `unsafe` audit ([unsafe-audit.md](../architecture/unsafe-audit.md)) made every other runtime export that reads a raw pointer `unsafe` (2026-11-28). `run_entry` stayed safe for one reason: one of its two callers, `kavach run --native`, is in `compiler/backend/cranelift`, where AGENTS.md section 8 doesn't allow `unsafe` without a decision record.

## Decision

1. `run_entry` is a `pub unsafe fn`. Its `# Safety` section says what the caller promises: the pointer is a program's entry function, compiled as `fn()`, or `fn() -> i64` when it can fail, whose code lives as long as the program; `start` ran first; and the thread's stack is `STACK_SIZE` bytes.
2. Each caller calls it in one `unsafe` block with a `SAFETY:` comment: `kv_main` in `runtime/native`, and `run_here` in `compiler/backend/cranelift/src/lib.rs`.
3. That block is the only `unsafe` in `compiler/backend/cranelift`. It is allowed on that one statement (`#[allow(unsafe_code)]`), not for the crate. AGENTS.md section 8 names it.

## Consequences

- The compiler checks every Rust caller of `run_entry`: a new one must write `unsafe` and say why it is right.
- The trust sits where it belongs: the JIT calls code it has just compiled, and only it knows that the pointer is right.
- `compiler/backend/cranelift` is no longer free of `unsafe`. Any other `unsafe` there still needs its own decision record.

## Alternatives considered

- **Keep it safe and documented** (as since 2026-12-03). Nothing in Rust stops a wrong call. Rejected: the audit marked every similar export `unsafe`.
- **A safe wrapper in `runtime/native` that takes the JIT module.** The runtime would depend on Cranelift, which it must not: it is linked into every built program. Rejected.
