# runtime/gpu/

GPU compute for `gpu fn` (spec [chapter 15](../../docs/spec/15-gpu/README.md), [decision 0044](../../docs/decisions/0044-gpu-through-wgpu.md)), through `wgpu`: a table of every device, the least busy or the chosen one running each piece of work (spec 15.6), a pipeline compiled once per kernel and device, and `map` over 32-bit items. Native code reaches it through `kv_rt_gpu` (`runtime/native/src/rt_gpu.rs`), so programs without GPU code don't link it (decision 0024). The kernels' WGSL comes from `compiler/backend/wgsl`.

| File | Job |
|---|---|
| [src/lib.rs](src/lib.rs) | Running a dispatch and reading its results back, leaving results in GPU memory |
| [src/later.rs](src/later.rs) | `reduce`: a `sum`, `min` or `max` in the GPU's queue, whose partials are read when they are needed |
| [src/device.rs](src/device.rs) | Opening one device, keeping its instance and adapter for surfaces; its count of work not finished, and a watch for its loss or running out of memory |
| [src/devices.rs](src/devices.rs) | The program's devices (spec 15.6): one table listed once, each opened when work first goes to it, opened again when it is lost, skipped once it fails; `pick` for each piece of work, the program's GPU for drawing (a software one when no other opens, spec 14.24.3), and the start's check |
| [src/first.rs](src/first.rs) | Drawing's head start (spec 15.6): the first screen or canvas opens the first discrete GPU Vulkan lists, device 0 whatever the other interfaces add, before they are listed; the table takes it as its device 0 |
| [src/split.rs](src/split.rs) | Splitting one big `map` across the GPUs (spec 15.6, decision 0144), as plain functions tested on any machine: whether its size pays, each device's speed (guessed by kind, then measured), and the run of items each takes |
| [src/background.rs](src/background.rs) | Work in the driver on threads of their own (opening a device for later, compiling kernels ahead), counted, so the program's end waits for it (`settle`): a process ended in the middle can hang |
| [src/choice.rs](src/choice.rs) | Which device gets the work, as plain functions tested on any machine: the least busy, a chosen one then the rest, a `gpu(n) fn`'s kernel line, `KAVACH_GPU` and `[run] gpu` (a number, a vendor, `software` or `low-power`), the start's messages |
| [src/map.rs](src/map.rs) | `map` and `read`, and running work on the chosen device with its items moved there through main memory, the next device when one is lost; a split `map`'s parts at once, one thread for each device |
| [src/listing.rs](src/listing.rs) | Listing every GPU for `system.gpus()` (spec 14.25), best kind first, without opening one; two of one model told apart by their bus; vendors by PCI ID; `KAVACH_FAKE_GPUS` in its place for tests |
| [src/draw.rs](src/draw.rs) | Drawing into windows and canvases for `std.gpu` (spec 14.24, decision 0106): a screen is a surface made on the window's own thread, sized at each frame; either of 1 or 4 samples a pixel; frames cleared, drawn with their clip, blending and mask, into the canvases `also:` too, and shown, by number |
| [src/canvas.rs](src/canvas.rs) | Canvases (spec 14.24.1): a texture of its own, of sRGB bytes or of floats (`Float16`, `Float11`, decision 0215), read back (floats as `f32`s) or sampled; its depths as a texture to compare with (spec 15.3); the other canvases a frame draws into at once |
| [src/lost.rs](src/lost.rs) | A lost GPU (spec 14.24.6, 15.6): the reasons and panics that name the loss, `GpuError.Lost` told from `Unavailable`, and `KAVACH_FAKE_GPU_LOSS`, which loses the drawing GPU at a frame for tests |
| [src/present.rs](src/present.rs) | A screen's present mode (spec 14.24.2): `Vsync`, `Mailbox` or `Immediate`, read with its samples and latency from one number, the mode it gets from what the GPU offers, and that mode's name |
| [src/features.rs](src/features.rs) | What the GPU that draws can do (spec 14.24.5): its limits, its number, and whether it is software |
| [src/pipelines.rs](src/pipelines.rs) | Pipelines by their module's text, each compiled in a form for each place it draws into (format, samples, blending, use of the mask): the plain form ahead, when a place opens or when made once one is open (spec 15.3) |
| [src/layout.rs](src/layout.rs) | A pipeline's layout, from its module's first line: the vertex's and instance's fields, the shared value's words, depth, textures, its shape (triangles, lines or points) and its blending (over, add or multiply), with the blend factors of each (spec 15.3) |
| [src/render.rs](src/render.rs) | Draws from 32-bit words, or a list kept in GPU memory, into a frame, with its depths and mask, inside its clip, binding the lists its shared value holds (spec 15.3, 14.24.1) |
| [src/indirect.rs](src/indirect.rs) | A draw's commands (spec 15.7): read by the GPU where they are, in one draw where it can, or read back and drawn one by one from the CPU where it can't; the numbers 0, 1, 2, … as indices for a draw without them |
| [src/picture.rs](src/picture.rs) | `picture`: draws into a texture off the screen, read back, for tests (decision 0106); `read_back`, a texture's pixels, as a canvas's |
| [src/texture.rs](src/texture.rs) | Textures by number, of four channels or one, changed in part, or a canvas's depths; depth and mask buffers (spec 15.3, 14.24.1) |
| [src/sampler.rs](src/sampler.rs) | How textures are sampled: blended or to the nearest pixel, clamped, repeated or mirrored past their edges; the one sampler a draw's textures share, the sampler that compares with a canvas's depths, and their bind group (spec 15.3, 14.24.1) |
| [src/ktx2.rs](src/ktx2.rs) | KTX2 files of compressed blocks (BC1 to BC7, ASTC 4×4) read with no library: the format, the size and each mip level's bytes, which `texture::compressed` uploads as they are (spec 14.24) |
| [src/slice.rs](src/slice.rs) | `slice`: a slice of a list in GPU memory made there, item `start + i * step` copied into item `i` (spec 15.4) |
| [src/filter.rs](src/filter.rs) | `filter`: the kernel's two runs over the same items, and where each workgroup's kept items start |
| [src/late.rs](src/late.rs) | The stop flags of `map`s that didn't wait for the GPU, read later (decision 0061) |
| [src/pipeline.rs](src/pipeline.rs) | Compiling each kernel into a pipeline once; a kernel whose loops surely end goes without `wgpu`'s loop counter ([decision 0077](../../docs/decisions/0077-kernels-whose-loops-end.md)); a kernel's WGSL checked with no GPU |
| [src/run.rs](src/run.rs) | `gpu.run` (spec 15.7): a kernel run on its lists where they are, in place, its buffers bound as its header says |
| [src/spare.rs](src/spare.rs) | Buffers of items and results no list holds any more, reused by the next `map` of the same size |
| [src/kept.rs](src/kept.rs) | Lists kept in GPU memory (spec 15.7): buffers made with room made first when the memory is full, items written over, a draw's list sent once |
| [src/upload.rs](src/upload.rs) | Items of 1 MB or more copied over through two buffers of our own, used in turn: `write_buffer` made a new 64 MB staging buffer every few chunks of a stream, at 100–280 ms each; and the words of a frame's draws, one after another in one buffer that later frames use again, so many draws make no buffer each |
| [src/timers.rs](src/timers.rs) | The GPU's own time for a frame's drawing and each `map`, from timestamp queries, when a trace or Tracy is on (spec 14.12, decision 0123); read back without waiting |
| [src/tests.rs](src/tests.rs) | A kernel on a real GPU: results, results left there and read back, a stop, big items through the upload buffers, a `gpu.run` setting its list in place (skipped without a GPU); what listing and opening the GPUs costs, timed by hand |
