# 15.8 GPU features

Some GPUs can do more than others. `gpu.features()` says what the program's GPU has, so a program checks before it uses a feature only some GPUs have. Such a feature is used only behind it: on a GPU without it, using it is a panic that names it.

```kavach
use std.gpu

gpu kernel fn total(i: Int32, inout sums: [Int32], xs: [Int32]) {
    const s = gpu.subgroup_add(xs[i])            // the sum of xs[i] over i's subgroup
    if gpu.subgroup_exclusive_add(1) == 0 {      // the first of its subgroup
        const _ = gpu.atomic_add(sums[0], s)     // one atomic a subgroup, not one an item
    }
}

gpu kernel fn total_plain(i: Int32, inout sums: [Int32], xs: [Int32]) {
    const _ = gpu.atomic_add(sums[0], xs[i])
}

fn sum(xs: [Int32]) -> Int32 {
    let sums: [Int32] = [0]
    if gpu.features().subgroups {
        gpu.run(total, xs.len(), sums, xs)
    } else {
        gpu.run(total_plain, xs.len(), sums, xs)
    }
    sums[0]
}
```

| `GpuFeatures` field | What it is |
|---|---|
| `subgroups: Bool` | Whether its kernels may use subgroup operations (below) |
| `atomics64: Bool` | Whether its kernels' atomics work on `Int`s and `UInt64`s (below): all four of them, as Vulkan and DirectX 12 GPUs give them. Metal has only their `min` and `max`, so there it is `false` |

- **The program's GPU** is the one its GPU work goes to first (15.6): the device `KAVACH_GPU` or `[run] gpu` names, or else the best one that isn't software. With none, every field is `false`. It doesn't change while the program runs. **(Accepted by a maintainer, 2026-12-09.)**
- It needs no capability, as a `map` and `gpu.run` need none. It opens the program's GPU, as its first GPU work would.
- Under `kavach test`, it is the real GPU's, as `gpu.limits()` is (14.24.5).

**Subgroups.** A GPU runs a kernel's numbers (15.7) in small groups that run together: a **subgroup**, of 4 to 128 numbers by the GPU. Its numbers can share values with no list in between, which makes sums and counts of many items much faster. In a `gpu kernel fn`, these give a value from every number of the subgroup that runs the call:

| Call | Gives |
|---|---|
| `gpu.subgroup_add(x)` | The sum of `x` over the subgroup |
| `gpu.subgroup_exclusive_add(x)` | The sum of `x` over the numbers of the subgroup before this one: 0 for its first |
| `gpu.subgroup_min(x)`, `gpu.subgroup_max(x)` | The smallest or the largest `x` over the subgroup |
| `gpu.subgroup_all(b)`, `gpu.subgroup_any(b)` | Whether `b` is `true` for every number of the subgroup, or for any |

- `x` is an `Int32` or a `UInt32`, and the result has its type; `b` is a `Bool`. A sum is checked as `+` is: an overflow panics. Any other type, as a `Float32`, is a `gpu` compile error (13.6).
- Only the numbers that reach the call take part: those that returned earlier, or took another branch of an `if`, don't.
- Anywhere but in a `gpu kernel fn`'s own body, they are a compile error, as atomics are (15.7): not in a `gpu fn` it calls, nor in a vertex or fragment fn.
- **Behind the feature:** where `gpu.features().subgroups` is `false`, each call is a panic, wherever the kernel runs: `gpu.subgroup_add needs subgroups, which this program's GPU doesn't have: check gpu.features().subgroups first` (the wording was accepted by a maintainer, 2026-12-09).
- **With `KAVACH_GPU=off`,** the program has no GPU, so `gpu.features().subgroups` is `false` and each call is that panic.
- **On the CPU,** where a kernel with little work runs (15.7), or one called directly as a function, when the program's GPU has the feature, each number is a subgroup of its own: `subgroup_add(x)` is `x`, `subgroup_exclusive_add(x)` is 0, and `subgroup_all(b)` is `b`. That is a size a GPU may have too. A run on a device that has no subgroups, when the program's GPU has them (15.6), goes to the CPU.
- **Results depend on the GPU:** which numbers share a subgroup, and how many, is the GPU's. So a kernel that uses subgroups gives the same results on every GPU and on the CPU only when it is written to, as `total` above is: every subgroup adds its sum once. `KAVACH_GPU=check` (15.2) doesn't compare such a kernel's lists, as it doesn't compare one with atomics.

Left out on purpose: subgroup operations on `Float32`, as a float sum would depend on the order (15.5 keeps sums exact) and a float minimum on how a GPU orders `NaN` (14.2); broadcasts and shuffles, a subgroup's size and a number's place in it, and subgroup barriers, which come with groups in unsafe kernels (15.9). **(Accepted by a maintainer, 2026-12-09.)**

**64-bit atomics.** A kernel's atomics (15.7) also change items of `Int`s and `UInt64`s, where `gpu.features().atomics64` is `true`: totals that don't fit 32 bits, and keys packed from two 32-bit numbers, as a depth and a number in a visibility buffer:

```kavach
use std.gpu

type Hit {
    pixel: Int32
    depth: Float32
    triangle: UInt32
}

// The nearest triangle at each pixel: its depth's bits high, its number low.
gpu kernel fn nearest(i: Int32, inout seen: [UInt64], hits: [Hit]) {
    const h = hits[i]
    const key = (UInt64(UInt32(1000000.0 - h.depth)) << 32) | UInt64(h.triangle)
    const _ = gpu.atomic_max(seen[h.pixel], key)
}
```

- A kernel takes such a list only `inout`, and only atomics change its items: reading `xs[j]` or setting it is a compile error. `atomic_add`, `atomic_min`, `atomic_max` and `compare_exchange` work as on `Int32`s, an add checked as `+` is.
- A kernel makes the 64-bit values it gives them only these ways: a number literal; `Int(x)` of an `Int32` or a `UInt32`, and `UInt64(x)` of a `UInt32`, which always fit; `<<`, `>>`, `|` and `&` of those, checked as on the CPU (1.8); and what an atomic gives, which it may also compare. Anything else with an `Int` or a `UInt64` is a compile error, as in any `gpu fn` (15.1).
- **Behind the feature:** where `gpu.features().atomics64` is `false`, each such atomic is a panic, wherever the kernel runs: `gpu.atomic_max needs atomics64, which this program's GPU doesn't have: check gpu.features().atomics64 first`. On the CPU they work as the CPU's own `Int`s and `UInt64`s.
- A list of `Int`s or `UInt64`s that a kernel changed comes back to main memory after the run: it isn't kept in GPU memory (15.7).
- On the GPU, an overflow's panic says what overflowed, not the values: `integer overflow: an atomic add doesn't fit in Int`, `integer overflow: a shift doesn't fit in UInt64`. **(Accepted by a maintainer, 2026-12-09.)**

**(Accepted by a maintainer, 2026-12-09.)** This is the smallest form: 64-bit values only for atomics. The fuller one would let a kernel's own body use `Int` and `UInt64` as ordinary values, with all their checked arithmetic, behind the same feature (wgpu's `SHADER_INT64`); it waits until a program needs it.
