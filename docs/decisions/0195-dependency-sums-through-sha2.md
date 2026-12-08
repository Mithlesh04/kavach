# 0195. A dependency's sum in `kavach.lock` is computed with `sha2`

- **Status:** Accepted
- **Date:** 2026-12-08
- **Changes:** spec [10.12](../spec/10-modules-and-packages/12-dependencies.md) (the sum in `kavach.lock`, a changed copy refused) and [10.5](../spec/10-modules-and-packages/05-command-line.md) (`kavach update`)

## Context

`kavach.lock` now records a SHA-256 sum of each git dependency's files beside its commit, and every build checks the copy in `kavach_modules/` against it (spec 10.12). The sum is computed in the compiler's driver (`compiler/driver`), which reads the lock and finds the dependencies.

The driver must stay buildable for the browser playground (decisions [0078](0078-browser-playground.md) and [0170](0170-editable-playground.md)), which has no C compiler for its target. Kavach's SHA-256 today comes from `ring` through `kavach_runtime_net` ([decision 0093](0093-std-crypto.md)). `ring` compiles C, so the driver can't use it.

## Decision

The driver depends directly on `sha2` 0.10, RustCrypto's SHA-256, written in pure Rust.

`sha2` is already in the build: `runtime/unpack` uses `lzma-rust2`, which depends on it. So `Cargo.lock` gains no new crate, only a new direct use of one it already has.

## Consequences

- The driver can compute and check sums without C, so the playground still builds.
- Two SHA-256 implementations are in the build: `ring`'s for `std.crypto` and the audit log, and `sha2`'s for the lock. Both give the same sums, and the unit tests in `compiler/driver/src/dep_sums.rs` check `sha2` against the standard's examples.
- If `lzma-rust2` ever drops `sha2`, the build gains one small crate.

## Alternatives considered

- **`ring` through `kavach_runtime_net`.** It needs a C compiler, which the playground's target lacks.
- **The CLI passes a hash function into the driver.** Every caller of `deps::resolve` (the pipeline, the options, the sources, the C sources) would need it, for no gain.
- **SHA-256 written by hand in the driver.** Decision 0093 keeps cryptography to vetted libraries.
