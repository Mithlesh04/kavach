# runtime/native/features (`kavach-runtime-features`)

The features of native programs that stand on other libraries: the network and its encryption, the GPU, windows, sound, images, Tracy and more. Each has a runtime entry of its own (`RtOp::entry`), which compiled code calls; the code behind it is in the crates beside `runtime/native`.

**Why a crate of its own.** Every program links [`runtime/native`](../README.md), so that crate must not refer to these libraries. Rust puts the generic code several modules share in any compiled unit of their crate. In one crate, a unit every program needs could name the network, and each program then loaded `rustls`, `ring`, SDL and Tracy's client. What isn't Rust code can't all be dropped after that ([decision 0024](../../../docs/decisions/0024-pay-only-for-what-you-use.md), [sizes](../../../docs/architecture/optimizer-review.md#what-hello-world-is-made-of-2026-12-16)).

**Rules.**

- `unsafe` is denied but for the uses [decision 0294](../../../docs/decisions/0294-runtime-features-crate.md) lists, each with its own `allow` and a `SAFETY:` comment. Another use needs a decision record.
- A module that needs one of these libraries goes here; everything else goes in `runtime/native`. That crate never depends on this one.
- What the core must know of a feature, the feature hands over when it is first used: the GPU sums to let go of after a panic (`rt_task_errors::GPU_SUMS`), an agent's collector (`rt_agents::AUDIT_FINISH`).
- The core's modules are imported at the crate's root, so `crate::heap` here is `kavach_runtime_native::heap`.
- `kavach build` links this crate's static library, which holds the core too.

| File | Job |
|---|---|
| `src/lib.rs` | The crate: its modules and their entries |
| `src/rt_agent_start.rs` | Starting an agent (spec 8.3): its audit log's seal and collector, which need `runtime/net`; the rest of an agent is in the core |
| `src/rt_room.rs` | `room_for(n)` (spec 5.10): the machine's memory, from `runtime/process` |
| `src/rt_clipboard.rs` | The clipboard (spec 14.17): text, pictures, HTML and lists of files through `runtime/core`; its own entry, so only programs that use it link `arboard` |
| `src/rt_ai.rs` | `ask<T>` (spec 8.4): the model call from `runtime/core`, the answer decoded as `T`, asked again when it doesn't fit |
| `src/rt_net.rs` | `std.net` (spec 14.10): TCP, with the code in `runtime/core` |
| `src/rt_fake_window.rs` | The `Window` and `Input` fakes of a native test (spec 11.2): the interpreter's windows in memory, from `runtime/core`, with the script `kavach test` hands over; screens that draw nothing, dialogs that cancel, fake trays |
| `src/rt_fake_net.rs` | The `Net` fake of a native test (spec 11.2): connections to the interpreter's fake server, from `runtime/core` |
| `src/rt_otlp.rs` | Log events, spans and metrics to an OpenTelemetry collector (spec 14.12), with `runtime/net`'s exporter; its own entry, so only programs that export link it |
| `src/rt_crypto.rs` | `std.crypto` (spec 14.19): its own entry, so only a program that uses it links `ring` and `argon2` |
| `src/rt_draw.rs` | `std.gpu`'s drawing (spec 14.24): its own entry, by number |
| `src/rt_gpu/check.rs` | `KAVACH_GPU=check` (spec 15.2): a `map`'s results on the GPU compared with the CPU's, floats with `near` |
| `src/rt_gpu/choice.rs` | Choosing a GPU (spec 15.6): the `GpuPlace` scope runtime/gpu asks, and the start's check that every GPU the program names is there |
| `src/rt_gpu/grouped.rs` | A sum per key on the GPU (spec 15.5): the kernel's table, read with keys in the order first seen, and the dict made from it; the CPU does it when a whole-number part leaves its type |
| `src/rt_gpu/keyed.rs` | Counts per key and first rows on the GPU (spec 15.5): the dict of counts, or the rows at each key's first place, from the kernel's table |
| `src/rt_gpu/range.rs` | `(a..b).map(f)` on the GPU (spec 15.2): the range's ends `GpuMap` gets, its first number and its length |
| `src/rt_gpu/slice.rs` | `xs[a:b:step]` of a list in GPU memory (spec 15.4): made there by the GPU when its items are only there or the slice stays there, else on the CPU |
| `src/rt_gpu/tensor.rs` | `std.tensor`'s operations on the GPU (spec 15.10, decisions 0254 and 0255): run where a tensor's numbers are, or with `KAVACH_GPU=on`; the result left only there until the CPU reads it; `where`'s three lists; `var`'s means first |
| `src/rt_gpu/tensor_rounding.rs` | `Float32` sums, means and variances along an axis on the GPU: each lane's exact parts divided and rounded once here, as `std.tensor.exact` does |
| `src/rt_gpu/kept.rs` | Lists kept in GPU memory while the program holds them (spec 15.7): brought back once when read, items set sent before the next GPU use, the one used longest ago let go when GPU memory is full |
| `src/rt_gpu/kept_table.rs` | The table of kept lists, one for each home: shared by tasks that take turns, a thread's own in an LLVM build (spec 15.7) |
| `src/rt_gpu/run.rs` | `gpu.run` on the GPU (spec 15.7): the kernel run where its lists are, which stay there; the CPU runs it when a list it sets is held elsewhere, or the work is small; `KAVACH_GPU=check` compares; a kernel's atomics (64-bit ones too) and subgroup calls on the CPU, lists of `Int`s sent and brought back each run, and `gpu.features()` (15.8) |
| `src/rt_gpu/groups.rs` | An unsafe kernel's groups on the CPU (spec 15.9): each number a coroutine that gives way at each barrier, the kernel's `inout` lists and the group's memory handed from number to number |
| `src/rt_gpu/written.rs` | `xs[i] = v` and `xs[a:b:step] = ys` on a kept list, in place with only those items sent; a draw's lists kept, and its indices checked once until they change (spec 15.7) |
| `src/rt_run.rs` | `std.process` (spec 14.23): its own entry, by the child's number; waiting lets other tasks run. Also `app.open` (14.30), which starts the system's program |
| `src/rt_window.rs` | `std.window` (spec 14.22): its own entry, so only programs with windows link `winit` |
| `src/rt_input.rs` | `std.input` (spec 14.26): its own entry, so only programs that read gamepads link SDL3 |
| `src/rt_audio.rs` | `std.audio` (spec 14.27): its own entry, so only programs with sound link `cpal` (on Linux, the code that loads ALSA on first use) |
| `src/rt_watch.rs` | `std.fs`'s `Watcher` (spec 14.3): its own entry, so only programs that watch files link `notify` |
| `src/rt_image.rs` | `std.image` (spec 14.29): its own entry, so only programs with images link the decoders |
| `src/rt_font.rs` | `std.font` (spec 14.31): its own entry, so only programs with fonts link the shaper |
| `src/rt_tracy.rs` | `kv_tracy_start`, which `main` calls in a program built with `--tracy` (decision 0123), so only such a program links Tracy |
| `src/rt_app.rs` | `std.app` (spec 14.30): folders and crash reports, the system's secret store (`kavach_runtime_process::keychain`), and the dialogs in an entry of their own, so only programs with dialogs link `rfd` |
