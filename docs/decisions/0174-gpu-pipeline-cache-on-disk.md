# 0174. The GPU driver's pipeline cache, saved on disk

- **Status:** Proposed
- **Date:** 2026-12-05
- **Changes:** spec [14.24.4](../spec/14-standard-library/24-gpu.md#14244-pipelines-kept-between-runs); `runtime/gpu`, `runtime/native`'s GPU and drawing calls, the interpreter's `std.gpu`

## Context

A game must not stutter when it compiles a shader (to-do step 7, item 3,
part (6)). Kavach already compiles every pipeline ahead, never in the
middle of a frame ([decision 0106](0106-drawing-on-the-gpu.md), spec
14.24). But each start of the program compiles them again: the driver
turns each one into the GPU's machine code, which can take long for many
pipelines. Decision 0106 wanted pipelines built at `kavach build`; a GPU
binary depends on the player's driver, so the part that can be kept is
the driver's own cache, saved after a run and read at the next start.

`wgpu` 30 has this: `PipelineCache`. A device made with the feature
`PIPELINE_CACHE` makes one with `Device::create_pipeline_cache`, given
the bytes a cache gave before (`PipelineCache::get_data`); each pipeline
made with it adds to it and is made faster from it. Only Vulkan has it
today (`wgpu`'s docs); on DirectX 12, Metal and OpenGL there is none.
Kavach lists Vulkan first, so a Windows or Linux machine with a Vulkan
driver uses it.

`create_pipeline_cache` is an `unsafe` function: the bytes given must be
bytes `get_data` gave. `wgpu-core` checks a header of its own: a magic
number, its cache format, the backend, the adapter's vendor and device,
and the driver's key. A file from another GPU, another driver or another
`wgpu` is dropped, and with `fallback: true` an empty cache is made in
its place. It does **not** check the bytes after the header (its hash
field is reserved and not checked), and those go to the driver as they
are. A file cut short by a crash, or damaged on disk, could reach the
driver.

`unsafe` is allowed in `runtime/gpu` only for [decision
0077](0077-kernels-whose-loops-end.md)'s one call (AGENTS.md section 8).
A second one needs this record.

## Decision

**Each program saves the driver's pipeline cache in its own cache folder
when it ends, and reads it when it opens the GPU. A file is given to
`wgpu` only when Kavach's own checksum shows it is exactly the bytes a
cache gave.**

1. **Where.** The program's cache folder, as `app.cache_dir(name)` gives
   it (spec 14.30, `runtime/core/src/app.rs`, `app::folder_for(Kind::Cache,
   …)`): `%LOCALAPPDATA%\name\cache`, `$XDG_CACHE_HOME/name` or
   `~/.cache/name`, `~/Library/Caches/name`. The file is
   `gpu/<key>` in it, `<key>` being `wgpu::util::pipeline_cache_key` of
   the adapter (`wgpu_pipeline_cache_vulkan_<vendor>_<device>`), so two
   GPUs keep two files. The system may clear the folder; the next start
   compiles again and saves again.
2. **The program's name.** `name` is the main file's name without
   `.kav`, as spec 14.30 names a program. `runtime/gpu` doesn't know it,
   so it gets `kavach_runtime_gpu::name_program(main_file)`: native code
   calls it from `runtime/native/features/src/rt_gpu.rs` (at the GPU's start) and
   `rt_draw.rs` (the first screen, canvas or pipeline) with
   `rt::main_file()`, and the interpreter from
   `compiler/interp/src/std_gpu.rs`. No name given (as in the WGSL
   backend's own tests): no file is read or written. Under `kavach
   test`, where folders are fake (spec 14.30), none is given.
3. **Which devices.** The device asks for `Features::PIPELINE_CACHE`
   only when its adapter has it. Without it, no cache is made, no file is
   read or written, and pipelines are made with `cache: None`, as today.
4. **Read.** When a device opens: the file is read; its first 8 bytes
   must be Kavach's magic `KVPCACHE`, the next 8 an FNV-1a 64-bit
   checksum (little-endian) of the rest, and the rest must match it.
   Only then is the rest given to `create_pipeline_cache`, with
   `fallback: true`. A missing, short or damaged file gives an empty
   cache, as on a first start; `wgpu`'s header check drops a file of
   another GPU, driver or `wgpu`. With `KAVACH_PAR_LOG=1`, a damaged file
   is noted: `kavach: GPU 0's pipeline cache <path> is damaged; a new
   one is made`.
5. **Used.** Every compute and render pipeline of that device is made
   with `cache: Some(&cache)`.
6. **Written.** When the program ends, in `runtime/gpu`'s `settle`,
   which the interpreter runs at its end and native code at exit
   (`rt_end::at_exit`): each open device's `get_data`, with the magic and
   checksum before it, written to `<key>.tmp` and renamed over the file,
   so another program reading it never sees half a file. Nothing is
   written when the bytes are the ones read at the start. A program
   that only draws registers the same end hook in `rt_draw.rs` (today
   only a program with GPU `map`s does). A file that can't be written
   is let go: the next start compiles again.
7. **The `unsafe` call.** One call, in one function of `runtime/gpu`,
   with this `SAFETY:` comment: the bytes are exactly bytes `get_data`
   gave, written by Kavach with their checksum and checked against it;
   `wgpu` checks that they came from this GPU, driver and `wgpu`
   version. The only bytes that pass are a file Kavach wrote, or one
   someone who can write the user's own cache folder made to match on
   purpose: such a person can already change the program itself.
8. **A pipeline made during a frame is reported.** With
   `KAVACH_PAR_LOG=1`, a pipeline form compiled at its first draw (spec
   14.24.1), which the frame waits for, is noted with the pipeline's
   number and the form: `kavach: pipeline 3 was compiled during a frame
   (Bgra8UnormSrgb, 4 samples, mask Inside); the frame waited for it`.
   This part needs no `unsafe`.

## Consequences

- A program's second start compiles its pipelines from the driver's
  cache, on Vulkan: fewer milliseconds before the first frame, most on
  drivers that keep no cache of their own (Android, some Linux drivers).
  Desktop drivers on Windows often keep their own, so the gain there may
  be small. On other backends nothing changes.
- A second `unsafe` call in `runtime/gpu`; AGENTS.md section 8 names it.
- A file per program and GPU in the user's cache folder. It grows with
  the pipelines a program makes, as the driver keeps every one it saw.
- A program's start reads one more file, when it opens the GPU.

## Alternatives considered

- **One cache folder for every Kavach program** (`%LOCALAPPDATA%\Kavach\gpu`,
  `~/.cache/kavach/gpu`, beside `kavach build --compress`'s `unpacked`
  folder, spec 10.5): needs no program name, so neither native code nor
  the interpreter would change. But programs would write over each
  other's files: each keeps what it read plus its own, so a file grows
  with every program run on the machine, and two running at once lose
  one's pipelines. Deleting one program's cache would delete all of them.
- **No checksum of our own:** fewer lines, but a file cut short or
  damaged after `wgpu`'s header would go to the driver, which some
  drivers don't survive.
- **No disk cache:** no `unsafe`, but every start compiles every
  pipeline again.
- **Compile at `kavach build`** (decision 0106's next stage): the
  machine code depends on the player's driver, so it can't be made on the
  developer's machine. Checking the shaders at build time is still to do,
  and needs `naga` as a direct dependency.
