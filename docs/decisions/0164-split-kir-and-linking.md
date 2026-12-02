# 0164. Split KIR into crates, and give linking its own

- **Status:** Accepted (compiler architecture is among a maintainer's priorities)
- **Date:** 2026-12-02
- **Changes:** `compiler/kir`, new crates `compiler/lower`, `compiler/passes`, `compiler/link` and `compiler/times`; the backends, `runtime/native` and the CLI. Rewrite R4 of the [compiler review](../architecture/compiler-review.md#rewrites-worth-a-decision-record)

## Context

`kavach-kir` held four things: the IR (`Program`, `RtOp`, `Shape`), the layouts and ABI that native code and the runtime share, lowering, and the passes. Lowering needs the whole front end (`ast`, `resolver`, `checker`, `driver`). The native runtime and the three backends need only the IR, but through `kavach-kir` they depended on the front end too:

- every edit to the checker rebuilt the runtime, which every native test links;
- the runtime's static library carried the front end's code (`staticlib` bundles every crate it depends on);
- the backends took the stage timer (`KAVACH_TIMES`) from the driver, and the LLVM backend depended on the Cranelift backend only to link.

## Decision

1. **`kavach-kir`** keeps the IR, `RtOp` and its op lists, `Shape` and its text form, list layout, the C ABI, `walk` and `borrows`. It depends on no other Kavach crate. `VariantValue` (an enum variant's number or text) is its own type here; lowering converts the syntax tree's.
2. **`kavach-passes`** holds the passes: KIR in, KIR out, and `PassSet`. It depends on `kavach-kir` only. Its tests lower small programs through `kavach-lower`, a development dependency.
3. **`kavach-lower`** holds lowering and `passes::finish`, which runs the passes in order with what lowering knows. It depends on the front end, `kavach-kir` and `kavach-passes`.
4. **`kavach-link`** holds linking (`link`, `link_library`, `Exe`, `build_folder`), Windows resources, `AppInfo` and app bundles, moved out of the Cranelift backend. Both backends call it; the LLVM backend no longer depends on Cranelift.
5. **`kavach-times`** holds the stage timer, moved out of the driver, so the backends need nothing from the front end to time their stages.

The code moved as it was; nothing behaves differently.

## Measurements

Windows, the same machine and build folder before and after, `cargo build -j 2`:

| What | Before | After |
|---|---|---|
| `cargo build -p kavach-runtime-native` after touching `compiler/checker/src/lib.rs` | 1 min 23 s (`checker`, `driver`, `kir`, `runtime-native` rebuilt) | 0.3 s (nothing rebuilt) |
| Runtime archive `kavach_runtime_native.lib`, release | 302.7 MB | 236.4 MB (−22%) |
| The same archive, development build | 265.6 MB | 169.2 MB (−36%) |
| "Hello world" from `kavach build`, development runtime (what `tools/cli/tests/size.rs` builds) | 697,344 bytes | 685,568 bytes |
| "Hello world" linked with the release runtime (`KAVACH_RUNTIME_LIB`) | 546,304 bytes | 542,208 bytes |

The archive was the measured cost: the linker reads all of it for every program. A program's own size barely changes, as the linker already left out the front end's code that nothing called.

## Consequences

- Editing the front end, lowering or a pass no longer rebuilds the runtime or the backends' dependency on it.
- Lowering and the passes meet at a crate boundary: a pass can't reach into the lowering state.
- Five compiler crates where there were two (`kir`, and linking inside Cranelift). A new runtime op still changes `kavach-kir` (`rt_op/ops/`), which rebuilds everything above it, as before.

## Alternatives considered

- **Modules under `kir/src/lower/` and `kir/src/passes/`.** Tidier folders, but the runtime would still depend on the front end, and the depth limit leaves no room to group further.
- **The stage timer in `kavach-kir`.** The driver would then depend on KIR, and every new op (a change to `kavach-kir`) would rebuild the driver and every tool on it.
- **The stage timer in `runtime/core`.** It already sits under the driver and the runtime, but it holds run-time values, not compiler tools.
- **Passes and lowering in one crate.** Smaller, and enough for the runtime; but the review asked for the boundary, and the passes needed nothing from lowering to move.
