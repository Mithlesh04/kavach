# 0220. Groups in unsafe kernels

- **Status:** Accepted by a maintainer (2026-12-09); built 2026-12-09
- **Date:** 2026-12-09
- **Changes:** spec [15.9](../spec/15-gpu/09-groups-in-unsafe-kernels.md), new; extends [0172](0172-lists-kept-on-the-gpu.md)

## Context

A `gpu kernel fn` (15.7) runs each number alone. A GPU runs numbers in groups that share fast memory and wait for each other at barriers; that is how a sum, a prefix sum or a sort of a million items runs in a few passes instead of many. A game engine needs these, written in Kavach (to-do step 5 item 2, step 7 item 3 part (3)).

A maintainer chose on 2026-11-15 that this comes as kernels in `unsafe` (spec 6.4): two numbers of a group can race on its memory, and a barrier that some numbers never reach can hang the GPU, which the compiler can't always see. `wgpu` still checks every index.

## Decision

1. **`unsafe gpu kernel fn f(i: Int32, g: Group, …)`.** The kernel names its group with one new type, `std.gpu`'s `Group`: `g.local`, its place in the group, and `g.size`. Its fields are `pub(read)`, so only `gpu.run` makes one and the kernel can't be called directly. The package needs `unsafe = true`.
2. **The size at the call:** `gpu.run(f, n, …, group: 256)`, as `n` is. 1 to 256, and `n` a whole number of groups, or a panic. The kernel's text is the same for every size: the runtime writes the size into it before it builds the pipeline, one pipeline for each size used.
3. **`gpu.group_memory<T>(n)`** in a `let` at the top of the kernel: a list read and set as an `inout` list is, zeros when each group starts, `n` a number written there. 16,384 bytes in all at most, what every GPU has.
4. **`gpu.barrier()`** only at the top of the kernel's body or of a loop placed so: the compiler refuses one in a branch, where it can see that some numbers may skip it, and `return` in an unsafe kernel. Whether a loop runs as often for each number isn't checked; that is the `unsafe` part.
5. **On the CPU, groups run one after another, and a group's numbers in order from barrier to barrier.** The interpreter keeps a frame for each number of the group and runs each stretch between barriers for each number in turn. Native code runs each number of a group as a coroutine that gives way at each barrier, the lists and the group's memory handed from one to the next.

## Consequences

- Group sums, prefix sums, sorts and tiled matrix products can be written in Kavach and give the CPU's results when nothing races.
- The CPU runs a group kernel more slowly than a plain one: a coroutine for each number, switched at each barrier.
- A barrier that a loop's condition makes some numbers skip is not caught; the spec says the results are not defined.

## Alternatives considered

- **The size written on the function, `gpu(group: 256) kernel fn`:** a second form beside `gpu(n) fn`, and a kernel tied to one size; at the call it is a value like `n`.
- **Safe kernels with group memory:** the compiler would have to prove there are no races and that every barrier is reached by all, which it can't in general.
- **Group memory as a parameter:** the GPU sets it aside before a group starts, so it belongs to the kernel, not to its caller.
- **Running a group's numbers on threads on the CPU:** lists are shared until changed, so numbers on threads would each change their own copy; handing the lists from number to number keeps one copy.
