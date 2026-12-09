# 15.9 Groups in unsafe kernels

A kernel's numbers run alone (15.7). Some work is much faster when numbers near each other share it: a sum of a million items is summed 256 at a time in memory a group of numbers shares, and only each group's sum is written out. GPUs run a kernel's numbers in such groups. An `unsafe gpu kernel fn` sees its group, the memory the group shares and the barriers where the group waits for all of its numbers ([decision 0220](../../decisions/0220-groups-in-unsafe-kernels.md)). It is `unsafe` (6.4): two numbers can race on the group's memory, and a barrier that some numbers of a group never reach can hang the GPU. Prefix sums and sorts are written with it in Kavach; the language has no form of them.

```kavach
use std.gpu

unsafe gpu kernel fn sums(i: Int32, g: Group, inout out: [Float32], xs: [Float32]) {
    let part = gpu.group_memory<Float32>(256)
    part[g.local] = if i < xs.len() { xs[i] } else { 0.0 }
    gpu.barrier()
    let s = g.size / 2
    while s > 0 {
        if g.local < s {
            part[g.local] = part[g.local] + part[g.local + s]
        }
        gpu.barrier()
        s = s / 2
    }
    if g.local == 0 {
        out[i / g.size] = part[0]
    }
}

// xs: a [Float32] of 1,000,000; out: a `let` [Float32] of 3,907 zeros
gpu.run(sums, 3907 * 256, out, xs, group: 256)      // one sum for each 256 items
print(out.sum(s => s))
```

**An unsafe kernel.** `unsafe gpu kernel fn` takes `g: Group` second, after the item's number, then lists and values as any kernel (15.7). Only a kernel may be `unsafe`, an `unsafe` one takes a `Group`, and only an `unsafe` one may. The package needs `unsafe = true` in `kavach.toml` (6.4), and `kavach audit` lists the kernel as unsafe code.

**`Group`**, of `std.gpu`, has two fields:

| Field | Is |
|---|---|
| `g.local` | The number's place in its group, an `Int32` from 0 to `g.size - 1` |
| `g.size` | The group's size, an `Int32`, as `gpu.run` gave it |

A group's own number is `i / g.size`, and its first number `i - g.local`. Its fields are `pub(read)` (10.1), so only `gpu.run` makes a `Group`: an unsafe kernel can't be called directly.

**Running one.** `gpu.run(f, n, …, group: size)` runs it in groups of `size` numbers; `group:` comes after the kernel's arguments, as a named argument does (3.2). It is given for an unsafe kernel, and for no other one: either mistake is a compile error.

- `size` is 1 to 256, the most every GPU runs in one group; `n` is a whole number of groups: 0, `size`, `2 * size`… Either otherwise is a panic (a contract): `contract failed: require group >= 1 and group <= 256 and n % group == 0, the groups gpu.run runs` (the wording was accepted by a maintainer, 2026-12-09). So every number of every group runs, and the kernel checks its lists' lengths itself, as `sums` does.
- No `unsafe { … }` is needed around the call: the kernel's author vouches for it, and a wrong size can't break memory, as every index is checked (accepted by a maintainer, 2026-12-09).
- Everything else is as 15.7 says: where it runs, the program's order, `KAVACH_GPU=check`.

**Group memory.** `let part = gpu.group_memory<T>(n)` is a list of `n` items of `T`: a number or `Bool`, or a record or tuple of 1 to 8 of them. Each group has its own, shared by its numbers, and all zeros (`false` for a `Bool`) when the group starts.

- It is read and set as an `inout` list of the kernel is: `part[j]`, `part[j] = v`, `part.len()`, with every index checked. Atomics don't work on it.
- It is made only in a `let` at the top of the kernel's body, not inside a branch or a loop, with `n` a number written there (`256`, not a variable): the GPU sets the memory aside before the group starts.
- A kernel's group memory is 16,384 bytes at most in all, 4 bytes for each number and each field of a record: every GPU has that much. More is a compile error.

**Barriers.** `gpu.barrier()` waits until every number of the group has reached it. After it, each number sees what the others wrote, to group memory and to lists, before it.

- Every number of a group must reach the same barriers, in the same order. So a barrier is a statement at the top of the kernel's body, or at the top of the body of a `for` or `while` loop placed so itself. Inside an `if`, `else`, `match` or block, or in a `gpu fn` the kernel calls, it is a compile error that says why.
- A loop with a barrier must run as many times for each number of the group: its range or condition is made of values the whole group shares (`g.size`, a list's length, a value the kernel takes, a constant). That isn't checked: when the numbers of a group disagree, the results are not defined, and the GPU may hang until the system resets it.
- `return` is a compile error in an unsafe kernel, and so are `break` and `continue` in a loop with a barrier: a number that leaves early skips the barriers after it.
- `gpu.barrier()` works only in an unsafe kernel; elsewhere it is a compile error.

**On the CPU** (with no GPU, under `KAVACH_GPU=off`, or when 15.7 says so), the groups run one after another. In a group, its numbers run in order, 0 to `g.size - 1`, up to the first barrier; then in order up to the next, and so on to the end. So the CPU and the GPU give the same results, unless numbers race: two numbers of a group set one item, or one reads an item another sets, with no barrier between them; or numbers of two groups touch one item of a list. A race gives one of the values written, never broken memory.

Left out on purpose: a group's number and count as fields (`i / g.size` is the number); groups of 2 or 3 dimensions; atomics on group memory; groups past 256 numbers on GPUs that run more; and a barrier for lists alone.
