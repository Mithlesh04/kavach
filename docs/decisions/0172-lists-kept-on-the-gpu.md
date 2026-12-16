# 0172. Lists kept on the GPU: across frames, written by range, by kernels, with atomics

- **Status:** Accepted
- **Date:** 2026-12-05
- **Extends:** [decision 0106](0106-drawing-on-the-gpu.md). **Amends:** [decision 0055](0055-gpu-results-stay-until-read.md)'s cap of four lists.

## Context

A 3D game needs data that lives on the GPU for the whole game: meshes drawn every frame, a particle swarm moved and drawn every frame, a grid of counters many GPU threads add to. Today ([to-do](../vision/todo.md), step 7 item 3, P1 asks (1), (2) and (7)):

- the runtime keeps at most 4 lists and 512 MB in GPU memory (decision 0055), so meshes push each other out;
- a draw uploads every list the CPU holds again, on every draw, and checks its indices again;
- changing one item of a kept list copies the whole list, and the next GPU use sends it all;
- a `gpu fn` writes only its own item's result: no other list, no atomics.

The options are in [gpu-buffers-options.md](../architecture/gpu-buffers-options.md). Decision 0106 rejected explicit GPU buffers, and decision 0055 rejected a `GpuList` type. **A maintainer chose (2026-12-04) to extend decision 0106, not reverse it:** lists stay the only GPU data, with lists kept across frames, writes of a slice, several `gpu fn`s sharing one list, and 32-bit integer atomics; no raw buffer handles. The details below were filled in following that choice.

## Decision

**1. A list stays on the GPU while the program holds it.** The program says nothing: no type, no call. A list any GPU call used (a `map`, `filter` or slice, a kernel run, a draw's vertices, instances or indices) stays in GPU memory until its last holder ends. Its type stays `[T]`.

```kavach
const ground = try load_mesh("ground.mesh")    // [Corner]
for _ in 0..frames {
    frame.draw(scene, ground)                  // sent at the first draw only
}
```

- **Copied back** at the first CPU read of its items after a GPU call changed it, once (decision 0055's fetch). `xs.len()` reads no items, so it copies nothing.
- **The CPU side.** A list whose items came from the CPU keeps its CPU copy, so reading it costs nothing. A list a GPU call made or changed has no CPU copy until it is read.
- **A draw of an unchanged list sends nothing**, and its indices aren't checked again.
- **Out of GPU memory:** the list used longest ago leaves, copied back first if the CPU has no copy. `KAVACH_PAR_LOG=1` notes it. This replaces decision 0055's cap of 4 lists and 512 MB.

**2. Writing items sends only those items.** `xs[i] = v` and `xs[a:b:step] = ys` (spec 2.19) on a kept list change it in place when nothing else holds it; the runtime's own hold doesn't count. Only the items set go to the GPU, before the next GPU call. A list whose items are only on the GPU isn't copied back for it.

```kavach
dots[3] = Dot(x: 0.0, y: 0.0, vx: 0.0, vy: 0.0)   // one item goes over; nothing comes back
```

- A list held twice is copied first, as any list is (2.2): on the GPU, when its items are there.
- A change of length (`push`, `pop`, `+=`, `remove`) copies the list back first if needed. The next GPU use sends it whole.

**3. Kernels: several `gpu fn`s read and write one list, in a fixed order.** A `gpu kernel fn` takes the item's number first, then lists and values. Its `inout` lists (3.9) it reads and writes at any index; its other lists it only reads. `gpu.run(f, n, …)` runs it for every number from 0 to `n - 1`, at once.

```kavach
gpu kernel fn move(i: Int32, inout dots: [Dot], dt: Float32) {
    const d = dots[i]
    dots[i] = Dot(x: d.x + d.vx * dt, y: d.y + d.vy * dt, vx: d.vx, vy: d.vy)
}

gpu.run(move, dots.len(), dots, 0.016)   // doesn't wait (decision 0061)
gpu.run(push_apart, dots.len(), dots)    // runs after move, and sees its writes
```

- **The order is the program's.** GPU calls (maps, kernel runs, draws, writes of items) run in the order the program makes them: each sees what the calls before it wrote, and nothing the calls after it write. A draw sees a list as it was when `frame.draw` was called. Inside one run, the items run in no fixed order.
- **Passing a list** follows 3.9: an `inout` argument is a `let` list or a field of one, and one list can't be given twice when one is `inout`. So two names never reach one list.
- **On the CPU** (no GPU, or `KAVACH_GPU=off`), `gpu.run` runs the items in order, 0 first. A kernel is also an ordinary function: a direct call runs one item.
- **Panics** (overflow, an index out of range) are those of the CPU, through the stop flag, as in a `map`.
- **The same results as the CPU**, unless items race: two write one item, or one reads an item another writes. A race gives one of the written values, never broken memory, since `wgpu` checks every index. So kernels need no `unsafe`.
- **At most 6 lists** a kernel, as every GPU binds 8 and Kavach uses 2 itself.

**4. Atomics on `Int32` and `UInt32` items.** In a `gpu kernel fn`, on an item of an `inout` list of `Int32`s or `UInt32`s: `gpu.atomic_add`, `gpu.atomic_min` and `gpu.atomic_max` give the old value, and `gpu.compare_exchange(item, expected, new)` gives `(old, swapped)`.

```kavach
const _ = gpu.atomic_add(cells[c], 1)    // many items may add to one cell at once
```

- An add is checked as `+` is: the old value shows an overflow, which panics.
- `compare_exchange` fails only when the item isn't `expected`. The compiler loops over WGSL's weak form.
- Final sums, minimums and maximums are the same on every run. Old values and `compare_exchange`'s results depend on the order, so they are outside the same-results promise, and `KAVACH_GPU=check` doesn't compare a kernel that uses them.

**Left out on purpose:**

- Raw GPU buffers, a `GpuBuffer` or `GpuList` type, and calls that keep or drop a list by hand.
- Pointer types (WGSL's `ptr`), and lists inside lists.
- Other atomics: sub, and, or, xor, exchange, load and store as calls; `Float32` and 64-bit atomics (native-only GPU features, P3 ask (17)).
- Atomics and list writes in a `gpu vertex fn` or `gpu fragment fn`: a draw stays read-only.
- Workgroup size, workgroup memory and barriers: step 5 item 2's kernels, in `unsafe` as a maintainer chose (2026-11-15). They can extend `gpu kernel fn` later.
- Sync between groups inside one run beyond what WGSL gives (none): order comes only between runs.
- Reading lists by index in a vertex or fragment fn: later, additively (to-do step 7 item 3 (1)).

## Consequences

- Meshes, swarms and counters stay on the GPU for a whole game, with no new type: decision 0106 holds, and decision 0055's "no `GpuList`" holds.
- Spec 15.1's bans on lists and `inout` in a `gpu fn` get one exception, `gpu kernel fn` (spec [15.7](../spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu)). Spec 15.2's "a list held by the runtime is copied before a change" no longer counts the runtime's own hold.
- Keeping GPU memory needs no capability, as a `map` needs none. This answers spec 15's open question.
- A kernel with a race can give different results on different runs. Only kernels say so in their name.
- To build, in order: the cap lifted and draws keeping their lists (`runtime/native/features/src/rt_gpu/kept.rs`, `runtime/gpu/src/render.rs`); writes of items sent by range; `gpu kernel fn` and `gpu.run` (parser, checker, WGSL backend, `runtime/gpu`, interpreter); atomics.

## Alternatives considered

- **Explicit buffers (`gpu.buffer`, option 1B):** more control, but a second way to hold GPU data, a handle that shares memory outside `Shared` (6.1), and a reversal of decisions 0106 and 0055.
- **A `gpu.keep(xs)` call:** says what the runtime already knows from who holds the list.
- **Keeping a list only from its second draw (option 7A):** spares lists made new each frame, but they leave when their holder ends anyway.
- **Writes through a plain `gpu fn` with `inout`:** a `map` gives one result per item; writes to other items need their own kind of function, run with a count.
- **An `Atomic<T>` item type:** a CPU form with shared meaning outside `Shared`, for four functions.
- **Kernels in `unsafe`:** without workgroup memory and barriers, nothing here can hang or break memory, so `unsafe` would only mark races.
