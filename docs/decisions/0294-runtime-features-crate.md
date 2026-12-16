# 0294. The runtime's features are a crate of their own

- **Status:** Accepted (a maintainer accepted it on 2026-12-16)
- **Date:** 2026-12-16

## Context

A program should pay only for what it uses ([decision 0024](0024-pay-only-for-what-you-use.md)). The native runtime has one entry for each feature, so the linker can leave out the features a program doesn't call. But all of the runtime was one crate, `runtime/native`, which used the network, the GPU, windows, sound and Tracy directly.

Rust puts the generic code that several modules of a crate share in any of the crate's compiled units. So a unit every program needs could name the network, and linking it loaded `rustls`, `ring`, SDL and Tracy's client into every program: 1,564 compiled units for one that prints "hi". The linker then drops what nothing calls, but not everywhere:

- **On Windows** it can drop Rust's code, not `ring`'s assembly: about 125 KB of encryption stayed in each program of 555 KB.
- **Tracy's client** runs code of its own as a program starts, and was seen in every program on Windows, with about 1.5 MB of memory.
- **On every system** the linker reads all those units, which is most of the time a build takes.

## Decision

1. The entries that need another library move to a crate of their own, `runtime/native/features` (`kavach-runtime-features`). It uses `runtime/native`, which never uses it and depends on none of those libraries.
2. What the core must know of a feature, the feature hands over when it is first used: GPU sums to let go of after a panic, an agent's log collector.
3. The new crate makes the static library `kavach build` links. The file keeps its name, `kavach_runtime_native` (`.lib`, or `.a` with `lib` in front), so packages and installed copies don't change.
4. **`unsafe` is allowed in `runtime/native/features` for these uses only**, each with a `SAFETY:` comment where it has a block. All but the two new entries' exports were in `runtime/native` before, and moved unchanged.

   | Where | What |
   |---|---|
   | 21 modules, through the `entry!` macro | Exporting an entry's unmangled symbol. Two entries are new: `kv_rt_agent_start` (`rt_agent_start.rs`) and `kv_rt_room` (`rt_room.rs`) |
   | `rt_tracy.rs` | Exporting `kv_tracy_start` |
   | `rt_ai.rs` | Calling the closure `wire` gave, compiled code |
   | `rt_gpu.rs` | A list's words read as bytes, and written as bytes (two blocks) |
   | `rt_gpu/groups.rs` | Calling a compiled kernel function; suspending the coroutine that runs (two blocks) |
   | `rt_net.rs`, `rt_fake_net.rs`, through the `opaque_kind!` macro | A connection kept in a heap object as an `Arc`'s raw pointer |

   The crate denies `unsafe` as the rest of the workspace does, and each use above has its own `allow`. No other use may be added without a decision record.

## Consequences

- **Linux, measured:** a program that prints "hi" loads 535 compiled units, not 1,564, with no `ring`, `rustls` or SDL. `kavach build` of it took 3.1 s, not 9.8 (median of 13, on one core of a busy server). The file keeps its size, 534 KB, as Linux's linker dropped that code before.
- **Windows, not measured yet:** about 125 KB of `ring` should go from each program, and Tracy's client with its memory.
- One object of Tracy's is still read on Linux: it defines a `dlclose`, which another library's call finds. Seven bytes of it reach the program, as before.
- **Speed:** the benchmarks of `everyday`, `json`, `lookups`, `channels` and `net` are level. In `tasks/shared`, with three workers at once, `Shared.update` takes 5 to 7% longer and `Shared.get` 8% less (medians over six variants of the program, old runtime against this one). Both run the same number of instructions as before, so the likely cause is where the linker places the code; that is not proven.
- A module that needs a new outside library goes in the features crate. A wrong place is a compile error, not a larger program found months later.
- Some functions of `runtime/native` are `pub` now, for the one crate that uses them.

## Alternatives considered

- **B. Leave the runtime one crate.** No new place for `unsafe`. On Linux the file is as small, 534 KB, but a build stays about three times as long. On Windows every program keeps `ring`'s 125 KB (of 555 KB before this work) and Tracy's client. Any change to the runtime can bring another library in.
- **Find and cut each path by hand** inside one crate: the compiler chooses where shared code goes, so the paths come back with the next change.
- **Several static libraries, one for each feature:** each would hold its own copy of Rust's standard library, whose symbols clash.
- **No `unsafe` in the new crate:** compiled programs find the entries by name, and exporting a name is `unsafe` in Rust 2024.
