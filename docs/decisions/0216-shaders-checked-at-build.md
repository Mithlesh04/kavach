# 0216. Shaders checked at build, with `naga`

- **Status:** Proposed (built 2026-12-09; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes, once accepted:** spec [14.24](../spec/14-standard-library/24-gpu.md) and [14.24.1](../spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces); `compiler/backend/wgsl/src/validate.rs`; `compiler/driver/src/draw_forms.rs`; `tools/cli/src/native.rs`

## Context

The compiler writes WGSL for every `gpu fn`: a module for each pipeline (15.3) and a kernel for each GPU `map` (15.2). Until now the GPU runtime was the first to read it, when the program ran: a module the GPU refused failed while a frame was drawn, far from the Kavach line that made it. A game engine wants every shader checked before it ships, and every pipeline known, so no frame meets a broken or missing one (to-do step 7, item 3 (6)).

`wgpu` reads and checks WGSL with `naga`, which is already in Kavach's build through `wgpu`. Using it from the compiler makes it a direct dependency of `compiler/backend/wgsl`.

## Decision

- **`naga` 30, the version `wgpu` 30 uses, with only `wgsl-in`**, is a dependency of `compiler/backend/wgsl`. It adds no crate to `Cargo.lock`.
- **`kavach build` and `kavach run --native` check every shader** after the WGSL backend writes them: each pipeline's module and each GPU op's kernel is read and validated by `naga`, with all its checks, for a GPU with none of `wgpu`'s optional features, as `runtime/gpu` opens one. A `map` whose kernel couldn't be written runs on the CPU, as before; a pipeline whose shaders couldn't be written is an error.
- **A refused shader is a build error** at the Kavach line that made it, with `naga`'s reason. The compiler wrote the shader, so the message says it is a bug in Kavach.
- **`KAVACH_PAR_LOG=1 kavach build` lists the pipelines** a program can make, each `gpu.pipeline` call with its fns and place, and the forms its frames can ask for at a draw (premultiplied blending, each mask), worked out from the program's `set_premultiplied` and `set_mask` calls. These are the forms a note may name while the program runs (spec 14.24.1).

## Consequences

- A broken shader stops the build, at its line, instead of a frame.
- A game reads at build which forms to draw once while it loads.
- Checking costs at most about a millisecond a program at build (the 69 GPU conformance programs, a debug build of the compiler, 2026-12-09); nothing changes at run time. `wgpu` still checks each shader again when the program makes it.
- The forms are the program's, not each pipeline's: a program listing three masks lists them for every pipeline, though it may draw only one pipeline with a mask.

## Alternatives considered

- **Checking with `wgpu` at build, on a GPU:** a build machine may have no GPU, and the check would depend on it. `naga` alone needs none.
- **Compiling the pipelines into the GPU's machine code at build:** that code depends on the player's GPU and driver, so it can't be made ahead; the driver's cache keeps it after a first run instead (decision 0174).
- **Compiling every listed form ahead when the program runs:** no frame would wait, but a program with many pipelines and masks would compile each pipeline in every form at its start. Left for a maintainer to choose.
- **Forms worked out for each pipeline:** which pipelines are drawn after which `set_mask` depends on the program's flow; a list for the whole program is simple and never misses one.
