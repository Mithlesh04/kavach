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

- **The program's GPU** is the one its GPU work goes to first (15.6): the device `KAVACH_GPU` or `[run] gpu` names, or else the best one that isn't software. With none, every field is `false`. It doesn't change while the program runs. **(For a maintainer's review, 2026-12-09.)**
- It needs no capability, as a `map` and `gpu.run` need none. It opens the program's GPU, as its first GPU work would.
- Under `kavach test`, it is the real GPU's, as `gpu.limits()` is (14.24.5).

**Subgroups.** A GPU runs a kernel's numbers (15.7) in small groups that run together: a **subgroup**, of 4 to 128 numbers by the GPU. Its numbers can share values with no list in between, which makes sums and counts of many items much faster. In a `gpu kernel fn`, these give a value from every number of the subgroup that runs the call:

| Call | Gives |
|---|---|
| `gpu.subgroup_add(x)` | The sum of `x` over the subgroup |
| `gpu.subgroup_exclusive_add(x)` | The sum of `x` over the numbers of the subgroup before this one: 0 for its first |
| `gpu.subgroup_min(x)`, `gpu.subgroup_max(x)` | The smallest or the largest `x` over the subgroup |
| `gpu.subgroup_all(b)`, `gpu.subgroup_any(b)` | Whether `b` is `true` for every number of the subgroup, or for any |

- `x` is an `Int32` or a `UInt32`, and the result has its type; `b` is a `Bool`. A sum is checked as `+` is: an overflow panics.
- Only the numbers that reach the call take part: those that returned earlier, or took another branch of an `if`, don't.
- Anywhere but in a `gpu kernel fn`'s own body, they are a compile error, as atomics are (15.7): not in a `gpu fn` it calls, nor in a vertex or fragment fn.
- **Behind the feature:** where `gpu.features().subgroups` is `false`, each call is a panic, wherever the kernel runs: `gpu.subgroup_add needs subgroups, which this program's GPU doesn't have: check gpu.features().subgroups first` (the wording is for a maintainer's review).
- **On the CPU,** where a kernel runs with little work or with `KAVACH_GPU=off` (15.7), or called directly as a function, each number is a subgroup of its own: `subgroup_add(x)` is `x`, `subgroup_exclusive_add(x)` is 0, and `subgroup_all(b)` is `b`. That is a size a GPU may have too. A run on a device that has no subgroups, when the program's GPU has them (15.6), goes to the CPU.
- **Results depend on the GPU:** which numbers share a subgroup, and how many, is the GPU's. So a kernel that uses subgroups gives the same results on every GPU and on the CPU only when it is written to, as `total` above is: every subgroup adds its sum once. `KAVACH_GPU=check` (15.2) doesn't compare such a kernel's lists, as it doesn't compare one with atomics.

Left out on purpose: subgroup operations on `Float32`, as a float sum would depend on the order (15.5 keeps sums exact) and a float minimum on how a GPU orders `NaN` (14.2); broadcasts and shuffles, a subgroup's size and a number's place in it, and subgroup barriers, which come with workgroup memory (15.7). **(For a maintainer's review, 2026-12-09.)**
