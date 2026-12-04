# 0170. An editable playground that runs programs in the browser

- **Status:** Proposed (for a maintainer's review)
- **Date:** 2026-12-05 (a maintainer asked for the record)

## Context

The docs site's playground (`/playground/`, [decision 0078](0078-browser-playground.md))
checks a program as the reader types, but does not run it. A sample's Run
button only reveals output the site build checked, so a reader can't change
a sample and see what it prints. 0078 left this open as milestone 2.

The site is static, on GitHub Pages: no server, and no cross-origin
isolation headers, so no shared memory and no threads in the browser.
Today's engine is `tools/playground/` built for `wasm32-wasip1`
(about 2.4 MB), run by a hand-written WASI shim, `website/lib/wasi-run.ts`.

What blocks building the interpreter (`compiler/interp/`) for `wasm32-wasip1`
(read from the manifests and code; no build was tried):

- **Threads.** `on_big_stack` (`compiler/interp/src/lib.rs`) runs every
  program on a new thread with a 256 MB stack, and each `spawn`ed task
  on a thread of its own. On `wasm32-wasip1` this compiles, but starting
  a thread fails when the program runs.
- **Crates that don't build for it:** `runtime/net` (`socket2`, `mio`,
  `quinn-proto`), `runtime/window` (`winit`, `softbuffer`), `runtime/input`
  (SDL3, C), `runtime/audio` (`cpal`), `runtime/watch` (`notify`),
  `runtime/dialog` (`rfd`), `runtime/gpu` (`wgpu`), and `runtime/process`
  (system calls only for Unix and Windows).
- **`runtime/net` is not only sockets.** `std.random` and `std.crypto` get
  their bits from it through `ring`, `std.log` sends OTLP through it, and
  a socket is a `Value` kind. `ring` compiles C, so it needs clang with
  the wasm32 target on the build machine (not checked).
- Probably fine (pure Rust, not checked): `runtime/core` without `devices`
  and `zstd` (as 0078 builds it), `runtime/image`, `runtime/font`,
  `runtime/matrix` (`gemm` without threads), and the compiler crates.

## Decision

**The playground runs programs: the interpreter, built for
`wasm32-wasip1`, in a Web Worker in the reader's tab. No server.**

1. **One engine.** `tools/playground/` gets a run mode beside its check
   mode: the program is a file in the shim's folder, standard input comes
   from an Input box, and output streams to the page as it is written.
   One file serves both, so the page downloads one engine.
2. **One cargo feature cuts the system parts.** `kavach-interp` gets a
   feature, `system`, on by default. Off, it leaves out `window`, `input`,
   `audio`, `watch`, `dialog`, `gpu`, `process`, and the socket half of
   `net`. `runtime/net` gets a `sockets` feature the same way, so random
   numbers and crypto stay. The left-out calls are answered by one small
   module (item 4). Natively nothing changes.
3. **No threads.** In the browser build the program runs on the engine's
   own thread, with a stack set when it is linked (16 MB, not 256 MB).
   `spawn`, `parallel_map` and `on threads` stop the run at the call with
   a message. Running tasks in turn on one thread is later work, decided
   only if readers ask for it.
4. **What each capability does there.**

   | Capability | In the playground |
   |---|---|
   | Console | Works: output streams to the page; input is the Input box's text. |
   | Fs | Works on a folder in memory, in the shim. It starts empty and is gone when the run ends. |
   | Clock | The real date and time. `sleep` really waits (the shim spins on the clock in the worker), and the wait counts toward the time limit. |
   | Env | No variables and no arguments. |
   | Net, Process, GPU, windows, sound, devices | Refused (below). |
   | `ask<T>` (AI) | Its dry-run form (spec 8.5): a generated answer, marked as one in the output. |

   A refused call fails with the error a machine without that thing gives,
   where the spec has one (`GpuError.Unavailable`, for example), so the
   program can handle it. Otherwise the run stops at the call with:
   `the playground can't use Net here: run this program with kavach run`.
5. **Limits, so a run can't freeze the tab.** The worker runs one fresh
   instance per run. The page ends it with `worker.terminate()` after
   10 seconds, or when the reader presses Stop; that stops even
   `for i in 0..infinity { }`, with no help from the program. The engine's
   memory is capped when it is linked (512 MB), so a list that grows
   forever ends in an out-of-memory message, not a crashed tab. Output
   stops at 1 MB. No step limit is needed: the worker is stopped from
   outside, and time is what the reader feels.
6. **Native code is not offered.** `kavach build` and `run --native` need
   a backend and a linker; the page says to install `kavach` for them.
7. **Size and loading.** The engine loads only when the editor opens (the
   playground page, or "Edit and run"), never with a docs page. Budget: at
   most 4 MB as sent, compressed. The first build measures it; if it is
   over, the largest parts go first (the built-in time zone copy, the
   compressors). The browser caches it.
8. **Samples.** Each sample's Edit button becomes "Edit and run": it opens
   the code in the playground, ready to run. The site build runs every
   runnable sample in the engine (Node, the same shim) and compares the
   output with its `.expect`. A sample whose output differs, or that needs
   something refused, opens for checking only, and the page says why.

This is docs-site work: it is on the to-do's docs-site track, and the docs
session builds it, the engine's cargo features included. It replaces 0078's
milestone 2 and settles its milestone 3: no threads for now.

## Consequences

- A reader edits any runnable sample and sees what it prints, with
  nothing installed and nothing sent anywhere. It costs nothing to host.
- Code runs only in the reader's tab, in a worker, under a time, memory
  and output limit; a bad program hurts only that tab's worker.
- Output in the browser can differ from `kavach run` for programs that
  use refused capabilities, tasks, or the environment. The page says so
  at each refusal, and the build's sample check catches the rest.
- `kavach-interp` and `runtime/net` get a cargo feature each, with the
  code paths that come with them; the gates must build both ways.
- The site build may need clang for `ring`; if not possible, `std.random`
  and `std.crypto` are refused in the playground too, until it is.

## Alternatives considered

- **A server that runs code** (as the Go and Rust playgrounds do). It
  runs everything, natively too, but it costs money each month, must be
  kept safe from abuse (mining, attacks sent from it), and needs someone
  to run it. Rejected: the site has no server (0033, 0078).
- **Compiling Kavach to WebAssembly in the browser** (a wasm backend,
  decision 0005). Programs would run at full speed, but it needs a
  compiler backend and a linker inside the page: far too big for now.
- **Stay read-only.** Nothing to build, but readers can't try a change,
  which is what a playground is for. Rejected.
- **Fake time, as Go's playground does** (`sleep` returns at once): a
  countdown would print all at once. A real wait is simpler and honest.
- **Threads through a service worker that adds isolation headers.** It
  would let `spawn` run, but it is fragile on GitHub Pages and reloads
  the page. Left for later, if readers ask for tasks.
