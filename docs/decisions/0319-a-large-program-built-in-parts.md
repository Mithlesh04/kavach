# 0319. A large program built in parts

- **Status:** Accepted (a maintainer, 2026-12-25)
- **Date:** 2026-12-23
- **Changes:** [0018](0018-llvm-backend-through-llvm-tools.md)

## Context

The LLVM backend wrote a whole program as one module, and ran `opt -O3` and then `llc` on it, one process each. Their time grows much faster than the size of the module. A test program using Roop, 1.2 million lines of IR, took 48 s to build on the build server, and 40 s of that was `opt` and `llc`, using one core of 64.

## Decision

1. **Parts.** A program of 100,000 lines of IR or more is split into parts of about 50,000 lines (`compiler/backend/llvm/src/parts.rs`). There are no more parts than the machine runs processes at once (`available_parallelism`), and at most 16. Each part runs `opt` and `llc` in a process of its own, all at the same time, and the linker joins the object files. A smaller program is one part, built exactly as before.
2. **What each part holds.** Each program function is defined in one part, the largest placed first, each in the smallest part so far. The other parts declare it. A function of fewer than 60 lines is also copied into every other part as `available_externally`, so LLVM can still inline it there. A program variable (the thread-local slots) is defined in the first part and declared in the others. Constants and the backend's own helpers are copied into every part, and LLVM drops them where they are unused. The C `main` is in the first part.
3. **`kv.<name>`.** A function defined in one part and called from another can't stay private to its module, so the linker sees its name. Each program function then gets the symbol `kv.<name>`, which no C function can have. Without this, a Kavach function named `connect` replaced the C library's `connect`, and every program using `std.http` crashed. Only the program's own private functions are renamed. Exported names (`main`, a library's exports, C functions) stay as they are.
4. The table of calls a panic prints (spec 5.6) is read from every part's object file.

## Consequences

- On the build server, the Roop test builds in 8.4 s, not 48 s. Its code generation takes 4 s, not 40 s. On a machine with fewer cores the gain is smaller, about as many times as it has cores, up to 16.
- **Memory:** the parts run at once. For the Roop test, all processes together peak at 1.57 GB, up from 836 MB, because each part reads every constant and all the debug metadata. The largest single process is the same size as before (448 MB).
- A function called from another part can't be inlined unless it is short. Its calls use the C calling convention, not a faster private one. This affects only programs past 100,000 lines. The benchmarks are smaller, so their code is unchanged.
- A split program's functions have the symbols `kv.<name>` in profilers that read the symbol table, such as `perf`. A smaller program keeps its plain names. Crash reports name functions from their own table, so they don't change.
- The number of parts depends on the machine's cores, so a large program's machine code can differ between two machines. Its behaviour is the same.
- The link is now the largest step for such a program: about 4 s with GNU `ld` through `cc`.

## Alternatives considered

- **One part, as before:** simplest, but 40 s of `opt` and `llc` for a program that uses a UI framework. Making functions smaller helped less: one exit block per function (commit `52322b9a28`) saved 4%. Releases as calls into the runtime saved nothing measurable.
- **Splitting after `opt`**, so only `llc` runs in parts and every call can still be inlined: needs `llvm-split` or `llvm-extract`, which rustup's `llvm-tools` doesn't ship. `opt`'s own 17 s would also stay on one core.
- **lld's LTO partitions** (`--lto-partitions`): the same splitting done inside the linker. But the call table needs the object file before the link, `-r` with LTO is limited, and Windows links with `link.exe`.
- **lld as the linker:** would shorten the link, which now takes the most time. That is a separate change to the linker on every system. It is left for its own decision.
