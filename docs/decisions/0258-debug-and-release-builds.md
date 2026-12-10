# 0258. Debug and release builds

- **Status:** Accepted (a maintainer's choice, 2026-12-10)
- **Date:** 2026-12-10
- **Changes:** spec [5.8](../spec/05-errors.md#58-when-a-program-stops), [7.4](../spec/07-contracts.md#74-how-contracts-are-checked), [10.5](../spec/10-modules-and-packages/05-command-line.md), [10.11](../spec/10-modules-and-packages/11-settings-reference.md), [12.7](../spec/12-maintainability.md#127-one-way-to-write-it); closes T1 of the [tooling review](../architecture/tooling-review.md#bigger-work-worth-a-decision-record)

## Context

Spec 5.8 (the error trace) and 7.4 (which contracts are checked) spoke of "debug builds" and "release builds", and 12.7 promised that a release build has no warnings. None of it said which command makes which kind. `kavach build` already optimized with LLVM and checked every contract, `kavach build --release` was not built, and `[build.release]` in `kavach.toml` was accepted and ignored. Decision [0213](0213-symbols-beside-the-program.md) had already put a symbol file beside every program `kavach build` writes.

The questions: what a debug build is, what `--release` changes, and whether `kavach build` stays optimized.

## Decision

1. **`kavach run` and `kavach run --native` are the debug kind.** Every contract is checked, an error `main` returns prints its error trace (5.8), and the code has line tables.
2. **`kavach build` stays optimized and checks every contract.** It is what most people build and test with, so it checks everything; its symbol file is the one of decision 0213.
3. **`kavach build --release` is the release kind:**
   - It checks the contracts `[build.release] contracts` asks for: `"public"` by default, the `require` and `ensure` of `pub` functions and methods and every invariant; `"all"`, every contract; `"none"`, only invariants.
   - A warning stops it, as an error does, unless `[build.release] warnings = "allow"`: the warnings are printed, then one error line, exit code 1, and no program is written.
   - It writes the same symbol file beside the program (a PDB on Windows, a `.debug` file on Linux), so profilers name its functions.
   - `kavach version` lists `--release` among the program's options.
4. **`[build.release]` is read only by `--release`.** Every other command checks every contract and only prints warnings.
5. **How it is built.** The CLI takes `--release` before the file and tells the driver (`kavach_driver::set_release`). The driver gives `Compiled::contracts` (`All` unless `--release`), and lowering leaves out the `require` and `ensure` checks of a function it doesn't check. The warning check is in the CLI's `shown`, which every build path goes through.

## Consequences

- A release build is faster where private functions have contracts, and still checks what callers outside a module pass in.
- A private function's broken `require` goes unnoticed in a release build: the body runs with the value. That is the trade 7.4 always described.
- CI can build with `--release` to refuse warnings.
- `"none"` keeps invariants, since a program can catch their error (7.3) and leaving them out would change what it does (for a maintainer's review).
- Not built yet: line tables a debugger reads for `kavach run --native`, whose code runs in memory.
- Built 2026-12-10: the error trace in `kavach run --native`, recorded only by its code (spec 5.8); a `catch` that handles an error ends its trace, in both debug kinds.

## Alternatives considered

- **`kavach build` as the debug kind, unoptimized:** builds would be faster, but the program people measure and ship would be a different one from the program they test, and decision [0018](0018-llvm-backend-through-llvm-tools.md) made LLVM the default for speed.
- **`--release` strips the symbols:** smaller to ship, but a profile or a crash dump of the shipped program would name nothing. The symbol file is beside the program, not in it, so it costs the program nothing.
- **Warnings as errors in every build:** stops work in progress for an unused name; only the build that ships needs to be clean.
