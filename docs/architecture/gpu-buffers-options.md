# GPU buffers, atomics, compute kernels and kept vertex data: options

Options for a maintainer, for four P1 asks of the game engine research ([to-do](../vision/todo.md), step 7, item 3): (1) GPU buffers the program owns, (2) atomics in GPU code, (3) explicit compute kernels (also step 5, item 2), and (7) vertex and index data kept on the GPU. Research only, 2026-12-03: source files and decision records were read, nothing was built or measured. The facts about `wgpu` and WGSL are from knowledge of `wgpu` and the WGSL specification, not checked against this repository's `wgpu` version.

## Summary

| Ask | Recommended | Why it is the smallest that does the job |
|---|---|---|
| (1) GPU buffers | **1A:** lists stay the only GPU data; a `gpu fn` may read other lists by index; the kept-lists cap becomes "while the program holds them" | No new type, no change to decision 0106; values stay copies |
| (3) Compute kernels | **3B:** a safe `gpu kernel(N) fn`, run with `gpu.run(…, groups: n)`; writes go through `inout` lists | `wgpu` keeps kernels memory-safe, so `unsafe` buys nothing but a grant every game must give |
| (2) Atomics | **2A:** `gpu.atomic_add`, `atomic_min`, `atomic_max`, `compare_exchange` on an item of a kernel's `inout` list | Four functions; no atomic type on the CPU |
| (7) Kept vertex data | **7A:** a list drawn twice unchanged stays in GPU memory; no API | Mostly `render.rs` and the kept-lists table |

**Decide (1), (2) and (3) together:** they answer one question, how GPU code names data other than its own item, and who may write it. Atomics need memory that many GPU threads write, which only (3)'s `inout` lists (or 1B's buffers) give. **(7) follows (1):** under 1A it is the same table with the same cap lifted, and can be built first.

**Accepted decisions touched.** The recommended set amends [decision 0055](../decisions/0055-gpu-results-stay-until-read.md)'s "up to four lists" (a new record, which also covers kernels). It leaves [decision 0106](../decisions/0106-drawing-on-the-gpu.md) as it is. 3B reverses a maintainer's choice of 2026-11-15 (workgroup kernels in `unsafe`, step 2 item 7 and step 5 item 2 of the to-do), which is a to-do note, not a decision record. **Option 1B changes two Accepted decisions:** 0106 rejected explicit GPU buffers, and 0055 records that a maintainer rejected a `GpuList` type.

## What there is today

- **GPU data is lists.** A `map`'s result stays in GPU memory until the CPU reads it (decision 0055); the compiler adds the fetch (`compiler/passes/src/gpu_stay.rs`). The runtime keeps at most 4 lists and 512 MB (`KEEP` and `KEEP_BYTES` in `runtime/native/features/src/rt_gpu/kept.rs`). The table holds a reference to each list, so a write copies the list first (copy-on-write), and the GPU copy stays true.
- **A kernel binds four buffers:** the items, the results, `info` (the count and captured numbers) and `stop` (the panic flag), with 256 items a workgroup (`runtime/gpu/src/lib.rs`). A `gpu fn` takes no lists, no `inout`, and gives one result per item (spec 15.1).
- **A draw uploads its data every time.** Vertices, instances, indices and the shared value held by the CPU each go into a new buffer through `create_buffer_init` on every draw (`runtime/gpu/src/render.rs`, lines 103 to 160). Only a list a GPU `map` left in GPU memory is drawn where it is. The index check (every index below the vertex count) also runs on every draw.
- **The device asks for the adapter's own limits** (`runtime/gpu/src/device.rs`, line 89), not `wgpu`'s smaller defaults.

## What `wgpu` and WGSL give

- **Storage buffers:** `var<storage, read> xs: array<T>` (read) or `read_write`, with the length known while running (`arrayLength`). Compute and fragment code may read and write them. Vertex code may only read them; writing there needs a native-only feature (`VERTEX_WRITABLE_STORAGE`). The portable limit is 8 storage buffers a shader stage; desktop adapters give more.
- **Atomics:** `atomic<u32>` and `atomic<i32>`, only in `read_write` storage and in workgroup memory. Operations: load, store, add, sub, min, max, and, or, xor, exchange and `atomicCompareExchangeWeak`. An atomic add wraps on overflow. No float atomics and no 64-bit atomics in core WGSL: they are native-only features (the P3 ask (17)).
- **Workgroups:** `@workgroup_size(n)`, fixed-size `var<workgroup>` arrays, `workgroupBarrier()` and `storageBarrier()`. The portable maximum is 256 items a group and 16 KB of workgroup memory.
- **Safety.** Every index into a buffer stays checked. WGSL's uniformity analysis refuses, when the shader compiles, a barrier that not every item of the group reaches, so a barrier can't hang the GPU. A data race gives one of the written values, not corrupt memory. A loop that never ends is stopped by `wgpu`'s loop counter, unless the kernel is marked under [decision 0077](../decisions/0077-kernels-whose-loops-end.md). So a kernel can be wrong or give different results on different runs, but it can't break memory safety.

## Kavach's rules every option must keep

- **Values are copies; only `Shared` shares** (spec [6.1](../spec/06-memory.md#61-level-1-automatic), [6.2](../spec/06-memory.md#62-level-2-shared-state)). A function that changes the caller's value says so with `inout` ([3.9](../spec/03-functions.md#39-inout-parameters)).
- **Capabilities:** GPU compute needs none, drawing needs `Window`, choosing a device needs `Gpu` (spec 15.6).
- **No new Rust `unsafe`.** None of the options needs one: `wgpu`'s buffer, atomic and workgroup calls are safe. Kernels reuse decision 0077's one trusted call as they are.
- **Same results as the CPU,** except GPU float results, which are outside the same-bits promise (spec 15.2). Whole-number overflow and an index out of range panic in compute work, and give a wrong value in a draw (spec 15.3).

## Ask (1): GPU buffers the program owns

### 1A. Lists stay the only GPU data, and GPU code may read other lists (recommended)

- **The cap goes.** A list a GPU call used stays in GPU memory while the program holds it. Lists nothing else holds leave first. When a buffer can't be made (out of memory), the oldest kept list leaves and the call tries again.
- **A `gpu fn` may read a list by index.** A parameter, or a record field, of type `[T]` with `T` one of the GPU types: `xs[i]` and `xs.len()`, read-only. Each such list is its own storage buffer. A `map` lambda may capture a list. A draw gives lists as list fields of its shared value.
- **A range is updated in place.** Today a write to a kept list copies it, because the table holds it. With 1A, when only the program and the table hold the list, the write goes in place and the table marks the changed range. The next GPU use sends only that range (`queue.write_buffer`, which the GPU queue keeps in order). This runs only on the copy-on-write path, so code that never uses the GPU doesn't pay for it.

```kavach
type Light {
    x: Float32
    y: Float32
    power: Float32
}

type World {
    time: Float32
    lights: [Light]                     // a list field: its own GPU buffer, read-only
}

gpu fragment fn lit(s: Spot, w: World) -> (Float32, Float32, Float32, Float32) {
    let sum = 0.0
    for i in 0..w.lights.len() {
        sum += shine(s, w.lights[i])    // a gpu fn of the program's own
    }
    (sum, sum, sum, 1.0)
}

lights[3] = Light(x: 1.0, y: 2.0, power: 5.0)   // only this item goes over
frame.draw(scene, ground, shared: World(time: t, lights: lights))
const next = cells.map(c => step(c, grid))       // `grid`, a captured list, read by index
```

- **Costs:** the checker's GPU rules (`compiler/checker/src/gpu_fit.rs` and its neighbours), the WGSL backend (`compiler/backend/wgsl`: bindings and indexes checked against the stop flag), `runtime/gpu` (`map.rs` and `render.rs` binding more buffers), the kept table and the list write path (`runtime/native`, `compiler/interp`). About 1,500 to 2,500 lines with tests.
- **Rules out:** explicit control of when a list enters or leaves GPU memory, and writing anything but each item's own result from a `gpu fn` (scatter writes, atomics). Kernels (3) add the writes. An explicit buffer type (1B) can still be added later; nothing here blocks it.
- **Fits:** no new type; values stay copies, as GPU code only reads; spec 15.2's "the runtime decides how long" stays true. It amends decision 0055's cap only.

### 1B. Explicit GPU buffers

A `GpuBuffer<T>` type, as `Texture` is one: made, updated by range, read back, drawn from and written by `map`s and kernels.

```kavach
let lights = try gpu.buffer(start)                        // GpuBuffer<Light>, in GPU memory
gpu.update(lights, 3, [Light(x: 1.0, y: 2.0, power: 5.0)])   // `inout`, as for a texture
frame.draw(scene, ground, shared: World(time: t, lights: lights))
swarm = swarm.map(step)                                   // writes into the buffer itself
const back = lights.read()                                // [Light]: waits for the GPU
```

- **Costs:** all of 1A's bindings, plus a new type through the checker, `stdlib/gpu/gpu.kav`, the interpreter, native run-time operations and every draw path. About 3,000 to 4,000 lines.
- **Rules out:** one model of GPU data. Programs then have two ways to hold it, lists that stay and buffers, and packages split between them. Once engines use it, it is hard to take back.
- **Fits badly:** a copied handle shares its GPU memory, which only `Shared` may do (6.1). Keeping 6.1 needs copy-on-write on the GPU (a copy made at the first update of a shared buffer). `Texture` already has this question: `gpu.update` changes the GPU pixels every copy sees but only the updated copy's CPU pixels (`stdlib/gpu/gpu.kav`, line 273). It also raises spec 15's open question, whether code that keeps GPU memory itself needs `uses Gpu`. **It changes decisions 0106 and 0055 (both Accepted).**

### 1C. Lift the cap only

The kept-lists table holds lists while the program holds them, and nothing else changes. It is part (a) of 1A. **It doesn't do the job:** vertex, fragment and compute code still can't read other data as arrays.

**Recommendation: 1A.** It gives arrays in every kind of GPU code and range updates, with no new type and no change to decision 0106. If a game later shows it needs explicit residency, 1B can be added on top.

## Ask (3): explicit compute kernels

Shared by both options: a kernel names its workgroup size, gets its place (`k.global`, `k.local`, `k.group`), may use workgroup memory and barriers, takes several lists (`inout` ones written, plain ones read) and numbers, and runs with a chosen number of groups.

```kavach
gpu kernel(256) fn block_sums(k: Kernel, inout sums: [UInt32], xs: [UInt32]) {
    let part = gpu.group_list<UInt32>(256)        // workgroup memory: the size is written in the code
    part[k.local] = if k.global < xs.len() { xs[k.global] } else { 0 }
    gpu.barrier()                                 // every item of the group reaches it: checked
    if k.local == 0 {
        let s: UInt32 = 0
        for j in 0..256 {
            s += part[j]
        }
        sums[k.group] = s
    }
}

gpu.run(block_sums, groups: (n + 255) / 256, sums, xs)   // doesn't wait, as a map (decision 0061)
print(sums[0])                                           // the copy back, as for a map's result
```

Rules both options share:

- The size `N` is a literal, 1 to 256. One dimension first; the kernel works out `x` and `y` itself.
- At most 8 list parameters, the portable limit; more is a compile error.
- The body follows the `gpu fn` rules (15.1), plus: indexing and assigning into `inout` lists, `gpu.group_list`, `gpu.barrier()` and the atomics of ask (2).
- A barrier must be reached by every item of the group: not inside an `if` or loop whose condition depends on `k.local`, `k.global` or list data. The checker checks it, as WGSL does, so the error names the Kavach line.
- Overflow and an index out of range panic with the CPU's message, through the stop flag, as in a `map`.
- An `inout` list stays in GPU memory until the CPU reads it, through decision 0055's fetch.
- **Results are outside the same-results promise** when items race (two write one place, or one reads what another writes without a barrier) or read an atomic's old value. `KAVACH_GPU=check` doesn't compare kernels.
- **Where it runs:** on a GPU only at first, a software GPU where there is no other (WARP on Windows, lavapipe on Linux). With none, `gpu.run` fails with `GpuError.Unavailable`. A CPU path (each group's items in turn, phase by phase between barriers) comes later. This departs from 15.1's "a `gpu fn` is also an ordinary function".

### 3A. Kernels in `unsafe` (a maintainer's choice, 2026-11-15)

`unsafe gpu kernel(256) fn …`, run inside `unsafe { }`. A package needs `unsafe = true` granted (spec 6.4), and `kavach audit` lists it.

- **Costs:** about 2,000 to 3,000 lines: the parser and checker (a new function kind, the barrier rule), the WGSL backend (workgroup memory, barriers, `read_write` bindings), `runtime/gpu` (dispatch with a chosen group count, several bindings) and the interpreter; plus the `unsafe` grant checks, which exist.
- **Rules out:** nothing. Loosening to 3B later is easy.
- **Fits badly:** every game would grant `unsafe` to its engine package for code that can't break memory safety, and `kavach audit` would flag every engine. `unsafe` would come to mean "may give different results" as well as "may corrupt memory".

### 3B. A safe `gpu kernel fn` (recommended)

The same kernels, without `unsafe`. The marker `gpu kernel` says what `unsafe` would have: its results may differ from run to run.

- **Costs:** the same as 3A, without the grant checks.
- **Rules out:** using `unsafe` later to mark nondeterminism alone; a tighter rule can be added if races turn out to bite.
- **Fits:** `wgpu` keeps every kernel memory-safe (bounds, barriers, loop counter). Kavach already has results outside the promise (GPU floats). Writes go through `inout`, so values stay copies.

### 3C. No kernels: building blocks in std

`std` gives prefix sums, sorts and histograms on the GPU, as spec 15.5 plans grouping. **It doesn't do the job:** the to-do says prefix sums and sorts are the engine's to write in Kavach, and culling, light binning and particle sorting each need their own kernel.

**Recommendation: 3B.** If a maintainer keeps 3A, everything else here stays the same.

## Ask (2): atomics in GPU code

Atomics need memory that many GPU threads write. Today no GPU code writes anything but its own result, so **atomics depend on (3)'s `inout` lists**, or on 1B's buffers.

### 2A. Atomic functions on an item of a kernel's `inout` list (recommended)

```kavach
gpu kernel(256) fn histogram(k: Kernel, inout bins: [UInt32], heights: [Float32]) {
    if k.global < heights.len() {
        gpu.atomic_add(inout bins[UInt32(heights[k.global] * 63.0)], 1)   // its old value may go unused
    }
}
```

- `gpu.atomic_add`, `gpu.atomic_min` and `gpu.atomic_max` give the old value; `gpu.compare_exchange(inout xs[i], expected, new)` gives `(old, swapped)`. They take items of `Int32` or `UInt32` lists, and of `gpu.group_list`s.
- The compiler declares a list `array<atomic<u32>>` when any atomic touches it, and reads and writes its other uses through `atomicLoad` and `atomicStore`, as WGSL requires.
- An add is checked, as `+` is: the old value shows an overflow, which panics through the stop flag. Min, max and compare-exchange can't overflow.
- Final sums, minimums and maximums are the same on every run; old values and compare-exchange results depend on the order, so they are outside the promise.
- **Costs:** about 300 to 500 lines on top of (3), in the checker and the WGSL backend.
- **Rules out:** atomics in fragment code (per-pixel counters, order-independent transparency), as 1A keeps draws read-only. They can come later, additively.

### 2B. An `Atomic<T>` item type

`[Atomic<UInt32>]`, with `.add(v)` and the rest as methods, as WGSL types it. It needs a CPU form with atomic meaning, which reads as shared state outside `Shared` (6.1), and one more type for a few functions. Not recommended.

### 2C. Methods on 1B's buffers

`bins.atomic_add(i, 1)` inside a kernel. Only with 1B.

**Recommendation: 2A**, 32-bit only. Float and 64-bit atomics stay native-only features, the P3 ask (17).

## Ask (7): vertex and index data kept on the GPU

### 7A. Kept by the runtime, no API (recommended)

A list a draw uses (vertices, instances or indices) stays in GPU memory in the same table as `map`s' lists. A list drawn again unchanged isn't uploaded again, and its index check isn't run again. Copy-on-write makes sure a kept list can't change under its GPU copy. To spare lists made new every frame (a user interface's quads), a list is kept from its second draw, and a list drawn once is uploaded as today.

```kavach
const ground = try load_mesh("ground.mesh")      // [Corner], made once
for _ in 0..frames {
    frame.draw(scene, ground, indices: ground_corners)   // uploaded at the second draw, then kept
}
```

- **Costs:** about 300 to 600 lines: `render.rs`, the kept table, and the native and interpreter draw calls passing the list itself, not its words.
- **Rules out:** saying "this mesh lives on the GPU" in the code; a program can't see whether a list is kept.
- **Fits:** decisions 0055 and 0106 as they are, once 1A lifts the cap (with 4 lists, meshes would push each other out).

### 7B. A `Mesh` made once, as a texture is

`const ground = try gpu.mesh(vertices, indices: corners)`, then `frame.draw(scene, ground)`. It can't be changed, so copies sharing it break no rule. About 400 to 600 lines (a type in `stdlib/gpu/gpu.kav`, a run-time operation, a table in `runtime/gpu`). A good fallback if a maintainer wants residency written in the code.

### 7C. Through 1B's buffers

Vertex and index buffers made with `gpu.buffer`. Only with 1B.

**Recommendation: 7A**, built first: it needs no API, and it removes every draw's uploads of unchanged data today.

## Order, if the recommendations are taken

1. A decision record covering 1A, 2A, 3B and 7A, amending decision 0055's cap; spec 15.1 (lists as read-only parameters), 15.2 (the cap), 15.3 (list fields of the shared value) and a new section for kernels and atomics, at the end of chapter 15.
2. 7A with the cap lifted: no API.
3. 1A's list parameters and range updates.
4. 3B's kernels, then 2A's atomics.
