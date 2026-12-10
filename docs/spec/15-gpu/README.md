# 15. GPU

Kavach runs data-parallel work on the GPU with no buffers, indices or launches in the code ([decision 0044](../../decisions/0044-gpu-through-wgpu.md)). Mark a function `gpu fn`, and `map` a list with it. Why it works this way, and what it costs, is in [architecture/gpu.md](../../architecture/gpu.md).

```kavach
gpu fn glow(x: Float32, gain: Float32) -> Float32 {
    let v = x
    for _ in 0..100 {
        v = v * 0.99 + gain
    }
    v
}

const bright = pixels.map(p => glow(p, 0.5))    // on the GPU for a long list
```

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 15.1 gpu fn | [01-gpu-fn.md](01-gpu-fn.md) |
| 15.2 Running on the GPU | [02-running-on-the-gpu.md](02-running-on-the-gpu.md) |
| 15.3 Drawing | [03-drawing.md](03-drawing.md) |
| 15.4 Slicing on the GPU | [04-slicing-on-the-gpu.md](04-slicing-on-the-gpu.md) |
| 15.5 Grouping and tables on the GPU | [05-grouping-and-tables.md](05-grouping-and-tables.md) |
| 15.6 Choosing a GPU | [06-choosing-a-gpu.md](06-choosing-a-gpu.md) |
| 15.7 Lists kept on the GPU | [07-lists-kept-on-the-gpu.md](07-lists-kept-on-the-gpu.md) |
| 15.8 GPU features | [08-gpu-features.md](08-gpu-features.md) |
| 15.9 Groups in unsafe kernels | [09-groups-in-unsafe-kernels.md](09-groups-in-unsafe-kernels.md) |
| 15.10 Tensors on the GPU | [10-tensors-on-the-gpu.md](10-tensors-on-the-gpu.md) |

## Open questions

- A `Slice` method in a `gpu fn`: its `Part` holds `Int?`s, which a `gpu fn` can't take (15.1). **Chosen 2026-11-22, for a maintainer's review:** no. Any slice in a `gpu fn` is a compile error that says why (15.4): it is the simplest rule, and the GPU has no lists to slice there. A `Part` of `Int32`s for the GPU could come later.
- **For a maintainer's review** (15.4, 2026-11-22): the GPU makes a slice of a list in its memory as a copy there, not yet a view read in place; it does so when the list's items are only there, or when the slice stays there too, and otherwise the CPU makes it; an empty slice is made on the CPU.
- `min` and `max` of `Float32` on the GPU. Float `min` and `max` must keep `NaN` last (14.2). `filter` of records and tuples is decided: the GPU gives the kept rows' places and the CPU takes the rows (15.5, [decision 0240](../../decisions/0240-grouping-on-the-gpu.md), for a maintainer's review). Float sums are decided: exact and rounded once, in any order ([decision 0135](../../decisions/0135-tables-and-grouping.md), which replaces [decision 0031](../../decisions/0031-loops-on-all-cores.md)'s in-order float sums for lists).
- **For a maintainer's review** (15.6, decision 0144): the size that pays for a split (a second of the CPU's time, 100 units of work for each word moved, then a tenth sooner by measured speeds with 2 ms a part); speeds guessed by kind at first (a discrete GPU as 8 integrated ones), then measured; a device not open yet not waited for; the first part's panic reported; `KAVACH_GPU_SPLIT`; no ranking by memory unless Kavach reads it through each system's own interface, which needs `unsafe` code and a decision record.
- **For a maintainer's review** (15.1, 2026-12-09): records and tuples of 9 to 16 fields are kept one object an item in native code, as flat lists hold at most 8 fields ([flat-lists.md](../../architecture/flat-lists.md)). So a `map` of them sends their fields to the GPU and takes the results back each time: they don't stay in GPU memory between `map`s or draws, which is slower but gives the same values. Raising flat lists' limit to 16 would let them stay.
- Mesh shaders and ray queries (2026-12-09, **for a maintainer's review**: waiting, not built). `wgpu` 30 has both only as experimental features, turned on by an `unsafe` call that Kavach's GPU layer may not make without a decision record (AGENTS.md section 8). Ray queries work only through Vulkan. Mesh shaders compiled from WGSL work only through Vulkan too, so not through DirectX 12 on Windows or Metal on macOS, and `wgpu` says lavapipe, the software GPU tests use (14.24.3), fails to run them. A program could not count on either, and the tests could not run them. They wait until `wgpu` makes them stable on more systems; then a `gpu.features()` call says whether the GPU has them, and their spec comes first.
- **Accepted by a maintainer** (15.8, 2026-12-09): `gpu.features()` describes the program's GPU, the first that GPU work goes to, and needs no capability; on the CPU each number of a kernel is a subgroup of one; a subgroup operation is a panic wherever it runs when that GPU has no subgroups; subgroups only on `Int32`, `UInt32` and `Bool`, with no broadcasts, shuffles, size or place yet.
- **Accepted by a maintainer** (15.8, 2026-12-09): 64-bit atomics in the smallest form, 64-bit values only for atomics (literals, `Int(x)` and `UInt64(x)` of 32-bit numbers, `<< >> | &`), behind `atomics64`, which means all four atomics; the fuller form, `Int` and `UInt64` as ordinary values in a kernel, waits. Such lists come back after each run, and the GPU's overflow panics don't show the values.
- **Accepted by a maintainer** (15.9, decision 0220, 2026-12-09): the group's size given at `gpu.run` (`group: 256`), 1 to 256, and `n` a whole number of groups, else a panic; no `unsafe { … }` around the call; `Group` with `local` and `size` only; group memory made only in a `let` at the top of the kernel, sized by a number written there, 16,384 bytes at most; a barrier only at the top of the body or of a loop placed so, `return` refused in an unsafe kernel; on the CPU, a group's numbers run in order from barrier to barrier.
- **For a maintainer's review** (15.10, decision 0254, 2026-12-10): tensor operations run on the GPU only when a tensor's numbers are in GPU memory already (or with `KAVACH_GPU=on`), never chosen by size; each result comes back to the CPU at once as well as staying there; a whole-number overflow sends the operation back to the CPU, which panics; a `Float32` `/` and `@` on the GPU follow 15.2's float rules, not the CPU's last bit, which 14.33 asked before.
- **For a maintainer's review** (15.10, decision 0255, 2026-12-10): a tensor result now stays only in GPU memory until the CPU reads it (the compiler fetches before each read of `items`, and before the runtime prints or compares a value holding a tensor); a program with no other GPU work keeps its tensors on the CPU even with `KAVACH_GPU=on`, so it doesn't link the GPU runtime; masks, `where`, `clamp`, conversions, `mean`, `var`, `std`, `argmin` and `argmax` run there too.
