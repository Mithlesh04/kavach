# What Kavach holds for games, and what the engine holds

An audit, 2026-12-10, of everything built in Kavach for the game engine: the game queue's tasks T-G-01 to T-G-56 (to-do step 7, item 3, and item 1's parts), and the spec sections they wrote in chapters 2, 9, 10, 14 and 15. Read only: no code moved.

The rule it checks (a maintainer, 2026-12-09): keep Kavach things, and the small pieces every game engine needs, in Kavach; everything else is the engine's. The layers (2026-12-02):

| Layer | Holds |
|---|---|
| **Core** | Only what plain Kavach code can't do: the compiler, the OS, the GPU, sound and input devices, timing, C and C++ calls |
| **Std-common** | Small pieces every engine needs, kept in `std` so each engine doesn't write its own |
| **Engine** | The frame loop, renderer policy, assets and streaming, the physics API, animation, the mixer's policy and the spatialiser, the 2D view, the editor |
| **Package** | Format readers, C bindings (Jolt, Steam Audio), netcode, voice |
| **Game** | Rules and content |
| **Service** | Servers: relay, voice, analytics |

"Common" means usable outside games too (a maintainer, 2026-12-10). Such pieces live in Kavach's `std`, as `std.tensor` does: vector maths, pictures, sound, video and GPU compute. Only game-specific policy and systems go to the engine.

## Summary

- **Nothing built in Kavach has to move out.** Every item below is core or a small common piece, and none holds engine policy: there is no renderer, camera, scene, entity system, input actions, tone mapping, spatialiser, bus or reverb in `runtime/` or `stdlib/`.
- **Four items are borderline** (marked *B* below): `voice.ramp`, the Opus codec, the Radiance and OpenEXR readers, and KTX2 parsing. Each could live outside Kavach. Each is small and also serves non-game programs, so the audit keeps them, and says what to stop adding there.
- **One overlap hurts.** `std.audio` grew a game mixer (exact start, ramps, a limiter, any number of voices), but the engine's plan (VAULTFALL's audio design, section 2) mixes every game sound itself, in Kavach, into one `audio.voice()`. The two hooks that plan needs are still missing: `sound.samples()` and a block fill. See [Sound](#sound).
- **Two asked hooks are missing:** `sound.samples()` and the running program's own folder in `std.app` (both asked 2026-12-08, to-do step 7, item 3).

## GPU

Everything here is core: GPU code is compiled by Kavach (`compiler/backend/wgsl`) and run through `wgpu` (`runtime/gpu`). Plain Kavach code can't reach the GPU any other way. What the engine builds on top is in the last column.

| Item | Task | Spec | Layer | Place right? | The engine's part on top |
|---|---|---|---|---|---|
| `gpu kernel fn` and `gpu.run`, on the CPU and the GPU | 03, 04 | [15.7](../spec/15-gpu/07-lists-kept-on-the-gpu.md) | Core | Yes | Particles, flocks, skinning, culling kernels |
| 32-bit atomics | 05 | 15.7 | Core | Yes | Histograms, counters, compaction |
| Lists read by index in vertex and fragment fns | 06 | [15.3](../spec/15-gpu/03-drawing.md) | Core | Yes | Bones, lights, materials tables |
| Workgroups, group memory, barriers (not built) | 07 | 15.8 (planned) | Core | Yes, as planned | Prefix sums and sorts, written in Kavach (already the engine's) |
| Repeat and mirror edges, blend modes, lines and points | 08 | 15.3 | Core | Yes | Debug lines, particles, which blend each pass uses |
| Float canvases, several pictures at once | 09 | [14.24.1](../spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces) | Core | Yes | Deferred shading, the G-buffer's layout, bloom |
| Canvas depths and `sample_compare` | 10 | 15.3 | Core | Yes | Shadow cascades, filtering, bias |
| Cube maps and texture layers | 11 | 15.3 | Core | Yes | Sky, reflection probes |
| Mipmaps made on the GPU | 12 | 14.24.1 | Std-common | Yes: it draws into one level at a time, which the API doesn't expose | When to make them |
| 16-bit textures (`gpu.texture16`) | 13 | 14.24.1 | Core | Yes | Heightmaps, normal maps |
| Indirect draws (`draws:` and `DrawCommand`) | 14 | 15.7 | Core | Yes | GPU-driven culling |
| GPU uploads from worker tasks | 15 | 14.24 | Core | Yes | Asset streaming policy |
| A lost GPU (`GpuError.Lost`) | 20 | [14.24.6](../spec/14-standard-library/24-gpu.md#14246-a-lost-gpu) | Core | Yes | Making its screens, pipelines and textures again |
| A changed `gpu fn` rebuilds its pipelines under `--hot` | 24 | [10.5](../spec/10-modules-and-packages/05-command-line.md) | Core | Yes | Nothing |
| Records of up to 16 fields in a `gpu fn` | 36 | [15.1](../spec/15-gpu/01-gpu-fn.md) | Core | Yes | Nothing |
| Storage textures (not built) | 37 | planned | Core | Yes, as planned | Compute-written pictures: post effects, terrain |
| Binding arrays (not built) | 38 | planned | Core | Yes, as planned | The material system |
| Shaders checked at `kavach build`, pipelines listed | 39 | [decision 0216](../decisions/0216-shaders-checked-at-build.md) | Core | Yes | Nothing |
| Limits, present mode, format, latency | 40 | [14.24.5](../spec/14-standard-library/24-gpu.md#14245-what-the-gpu-can-do) | Core | Yes | Quality presets chosen from the limits |
| HDR screens (`hdr: true`) | 55 | [14.24.2](../spec/14-standard-library/24-gpu.md#14242-present-modes) | Core | Yes | Tone mapping (already left out of Kavach) |
| Subgroups, 64-bit atomics (not built) | 33, 34 | planned | Core | Yes, as planned | Faster reductions |
| Mesh shaders, ray queries (waiting on `wgpu`) | 35 | open question in 15 | Core | Yes, when they come | Nothing yet |
| KTX2 files of compressed blocks (`gpu.compressed_texture`) | earlier | 14.24 | Std-common *B* | Keep | Which textures to stream, and when |

*B*, KTX2: reading the KTX2 container is a format reader, which the layers give to packages. The minimal hook would be a call taking raw blocks, a block format, a size and levels. It stays because KTX2 is the GPU's own texture container, as PNG is for pictures, and the code is one file (`runtime/gpu/src/ktx2.rs`). Basis Universal transcoding stays a package, as planned.

## Sound

| Item | Task | Spec | Layer | Place right? | Notes |
|---|---|---|---|---|---|
| Sound output on the device's thread, the mixer that sums voices | earlier | [14.27](../spec/14-standard-library/27-audio.md) | Core | Yes | Kavach code can't run on the sound thread yet (14.27's open question: a calling rule that never allocates), so the sum must be the runtime's |
| The resampler (windowed sinc) | 16 | 14.27 | Core | Yes | Part of playing a sound at the device's rate |
| `audio.now()` and `play(at:)`, exact to the sample | 16 | 14.27 | Std-common | Yes | The sound clock only the runtime can read. An engine mixer needs it too, to line up its own blocks |
| `voice.ramp(volume, seconds)` | 16 | 14.27 | Std-common *B* | Keep, grow no further | A music player's crossfade needs it too. The engine's mixer makes its own ramps |
| The soft limiter on the final sum | 16 | 14.27 | Std-common | Yes | A safety on what reaches the speaker. The engine's master limiter (threshold, release, look-ahead) is policy and stays the engine's |
| Any number of voices | 16 | 14.27 | Std-common | Yes | Voice priority and stealing stay the engine's |
| Listing and choosing devices, up to 8 channels | 17 | 14.27 | Core | Yes | Nothing |
| Opus encoder and decoder, Ogg Opus files | 18 | 14.27, [decision 0210](../decisions/0210-opus-through-libopus.md) | Std-common *B* | Keep | See below |
| Recording (`audio.listen`) | earlier | 14.27 | Core | Yes | Nothing |
| `sound.samples()` (**missing**) | asked 2026-12-08 | 14.27 | Std-common hook | Should be built | The engine's mixer must read a decoded sound's samples. Until then VAULTFALL ships effects as WAV and reads them with its own WAV reader |
| Block fill for `audio.voice()` (**missing**) | asked by VAULTFALL | 14.27 | Std-common hook | Should be specified | `voice.fill` calls a function once per sample frame. An engine that mixes 480-frame blocks in Kavach needs to hand over a `[Float32]` block in one call |

*B*, `voice.ramp`: it overlaps the engine's mixer, but it is one function and a non-game program can't fade a `play` voice smoothly without it. Buses, effects, filters, Doppler, ducking, 3D sound and voice priority must not be added to `std.audio`: they are the engine's mixer policy.

*B*, Opus: Opus is a codec, and voice is a package's work. Since [decision 0208](../decisions/0208-prebuilt-and-cpp-c-files.md) a package can carry C files, so a `kavach-opus` package could hold libopus. It stays because `audio.decode` reads Ogg Opus files with the same libopus, and moving the encoder alone would put two copies of libopus in a program. Jitter buffers, echo cancelling (AEC3) and voice chat stay packages, as planned.

**The overlap that hurts.** Task 16 built a game mixer in `std.audio`. VAULTFALL's audio design (section 2) instead mixes every game sound in Kavach, in the Swarm engine, into one `audio.voice()`, for pitch, Doppler, filters and buses. So the engine won't use most of task 16, and waits for the two hooks above. Recommendation: build `sound.samples()` now (it is queued as K-samp), specify a block fill, and add nothing more to the `std.audio` mixer.

## Video and pictures

| Item | Task | Spec | Layer | Place right? | Notes |
|---|---|---|---|---|---|
| `std.video`: encoding canvases into packets, decoding packets into textures, AAC | 50, 51, 53 | [14.38](../spec/14-standard-library/38-video.md) | Core | Yes | Through the system's media frameworks. MP4 and WebM are a package's; the clip buttons and the "last 30 seconds" buffer are the engine's or the game's. The spec already says so |
| Hardware video on Linux (parked) | 52, 54 | 14.38 | Core | Yes, when built | Nothing |
| 16-bit PNG (`image.decode16`, `image.png16`) | 13 | [14.29](../spec/14-standard-library/29-image.md) | Std-common | Yes | PNG is already `std.image`'s |
| Radiance `.hdr` and OpenEXR into float pictures | 48 | 14.29, [decision 0206](../decisions/0206-openexr-through-exr.md) | Std-common *B* | Keep | See below |

*B*, float pictures: both are format readers, which the layers give to packages. Radiance `.hdr` is small and could be written in Kavach. OpenEXR comes from the `exr` Rust crate, which a package can't carry (packages carry C). Both stay, as `std.image` is where Kavach reads pictures, and HDR skies are common to all 3D programs. Game content formats must not be added to `std.image`: glTF, FBX, DDS and Basis stay packages.

## CPU, memory and the language

| Item | Task | Spec | Layer | Place right? | Notes |
|---|---|---|---|---|---|
| `std.vec`: vectors, matrices, quaternions, `Mat4.inverse` | 27 | [14.28](../spec/14-standard-library/28-vec.md) | Std-common | Yes | Written in Kavach, but the compiler turns its types into WGSL's inside a `gpu fn`, and SIMD will come in the compiler. The engine adds `slerp`, `nlerp` and its axes in its own `maths.kav`, which is right |
| SIMD for `Vec4<Float32>` and `Mat4<Float32>` (open) | 29 | 14.28 | Core | Yes | Compiler work |
| Small records as plain values in loops | 28 | step 2, item 7 | Core | Yes | Compiler work |
| `Columns` (struct of arrays) | 30 | [2.26](../spec/02-types/26-column-layouts.md), [decision 0218](../decisions/0218-column-layouts.md) | Core | Yes | A language feature. An entity system on top of it is the engine's or a package's |
| A frame's scratch memory, measured | 31 | none | Core | Yes | A benchmark only; no region was built |
| Hot reload in native code, and when fields change | 25, 26, 45 | 10.5, [decision 0211](../decisions/0211-native-hot-reload.md), [decision 0212](../decisions/0212-hot-reload-when-fields-change.md) | Core | Yes | Reloading data files and assets (VAULTFALL's F8) is the engine's or the game's |
| Debug symbols for profilers and debuggers | 32 | [decision 0213](../decisions/0213-symbols-beside-the-program.md) | Core | Yes | Nothing |
| Tracy, one row per task | 49 | [decision 0175](../decisions/0175-tracy-fibers.md) | Core | Yes | The engine's own zones are its own |
| The running program's own folder in `std.app` (**missing**) | asked 2026-12-08 | [14.30](../spec/14-standard-library/30-app.md) | Std-common hook | Should be built | For shipped assets and libraries. Until then VAULTFALL reads `content/` relative to the working folder |

## Tasks, the network and files

| Item | Task | Spec | Layer | Place right? | Notes |
|---|---|---|---|---|---|
| `spawn cores` on every core with Cranelift; a waiting task gives its worker away | 41, 42 | [9.8](../spec/09-concurrency/08-how-tasks-run.md) | Core | Yes | A job graph for a frame is the engine's |
| One-sender channels (a ring between cores) | 43 | [9.4](../spec/09-concurrency/04-channels.md) | Core | Yes | Also Rath's ask |
| `tasks.set_priority` | 44 | [9.9](../spec/09-concurrency/09-thread-priority.md) | Core | Yes | Which task runs high is the engine's |
| UDP in batches | 56 | [14.10](../spec/14-standard-library/10-net.md), [decision 0209](../decisions/0209-udp-in-batches.md) | Core | Yes | Netcode on top is a package (it is: `kavach-swarm/packages/netcode`) |
| Batched file reads (IOCP, io_uring) | 47 | measured | Core | Yes | Asset streaming policy is the engine's |

## Building and C

| Item | Task | Spec | Layer | Place right? | Notes |
|---|---|---|---|---|---|
| Prebuilt libraries, C++ files, include folders, flags for one file | 21, 22, 23 | [10.7](../spec/10-modules-and-packages/07-interop.md), [decision 0208](../decisions/0208-prebuilt-and-cpp-c-files.md) | Core | Yes | The Jolt binding is a package (it is) |
| Records by value to C on ARM64 | 46 | 10.7 | Core | Yes | Nothing |
| The Linux path checked in Docker | 19 | none | Core (checks) | Yes | Nothing |

## Mod scripting (not started)

Safe mod scripting (to-do Later, item 6; taken after item 3) splits in three. No name such as `std.plugin` is in the spec yet.

| Part | Layer |
|---|---|
| Loading Kavach code with only the capabilities granted to it, with limits on time and memory, and no way out | Core: only the compiler and runtime can promise it |
| The mod API: what a mod may read and change, its events, finding and listing mods | Engine |
| The mods themselves, and VAULTFALL's creator scripts | Game |

Keep Kavach's part to the sandbox and one way to call into it. The engine decides what a mod sees.

## The engine's repository

The engine is Swarm 0.1, in `D:\Projects\kavach-swarm\engine` (7 files, about 1,140 lines: the frame loop on a fixed tick, entities, the grey-box renderer, cameras, input actions, maths). Its packages are in the same repository: `packages/jolt` (a safe Jolt binding over joltc) and `packages/netcode` (state sync for up to 4 machines). The game, VAULTFALL, is in `D:\Projects\vaultfall`. Its `docs/tech/architecture.md` uses the same layers as this page.

What the audit found there:

- **No duplicate of Kavach's work, and none the other way.** The engine uses `std.window`, `std.input`, `std.gpu`, `std.vec`, `std.net`, `std.time`, `std.random` and `std.math` as they are. Kavach holds none of the engine's parts.
- **The engine's mixer plan and `std.audio` overlap** (see [Sound](#sound)). The engine expects `sound.samples()` and a block fill, which Kavach doesn't have.
- **`packages/jolt` has its own `Vec3`, `Quat`, `Vec4` and `Mat4`**, laid out as joltc's structs so they go to C through a pointer. That is right for a C binding. If Kavach someday promises that a record of plain numbers has C's layout (10.7), the package could take `std.vec`'s types directly.
- **The packages live inside the engine's repository**, though VAULTFALL's layers name them as repositories of their own (`kavach-jolt`, `kavach-netcode`). That is the engine's to fix, not Kavach's.
- **The game's docs are behind Kavach.** `architecture.md` section 6.1 and `rendering-and-performance-budgets.md` say kernels, atomics, render targets, shadow maps, indirect draws and Opus are not built. All were built on 2026-12-09.

## What to do

1. Build `sound.samples()` (queued as K-samp) and the running program's own folder in `std.app`.
2. Specify a block fill for `audio.voice()`, with the engine's 480-frame blocks in mind.
3. Add nothing more to the `std.audio` mixer, `std.image`'s formats or `gpu.compressed_texture`'s containers. New mixer policy, content formats and texture transcoders go to the engine or a package.
4. Keep the unbuilt GPU tasks (07, 33, 34, 37, 38) in Kavach as planned: each is a GPU feature only the compiler and runtime can give.
5. Keep mod scripting's Kavach part to the sandbox.
