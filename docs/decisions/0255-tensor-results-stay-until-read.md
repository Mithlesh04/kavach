# 0255. Tensor results stay on the GPU until read, and only GPU programs link it

- **Status:** Proposed (2026-12-10)
- **Date:** 2026-12-10
- **Changes:** spec [15.10](../spec/15-gpu/10-tensors-on-the-gpu.md); changes points 3 and the last consequences of [0254](0254-tensors-on-the-gpu.md); builds on [0055](0055-gpu-results-stay-until-read.md)

## Context

Decision 0254 brought every tensor result back to the CPU at once, so a chain of cheap operations was no faster on the GPU than on the CPU: on the build server's software GPU, ten item-by-item operations on a million `Float32`s took 71 ms there and 31 ms on the CPU. And every native program using `std.tensor` called the GPU runtime, so it linked it: its random numbers have a GPU `map`, so every list slice in such a program was written for the GPU, even before 0254.

## Decision

1. **Results only in GPU memory until read.** A tensor operation on the GPU leaves its result there, not written on the CPU yet, as a `map`'s result in a variable is (0055). Operations that can't stop the kernel (floats, comparisons, `where`, `clamp`) don't wait for the GPU either.
2. **The compiler fetches before each read** (`compiler/passes/src/gpu_tensors.rs`). Every read of a `Tensor`'s `items` brings its numbers back first, once before a loop that reads a tensor it doesn't change; but not a read that keeps them there: another GPU operation's, a new tensor made of them (`reshape`), the length, setting items. A value holding a tensor that the runtime reads itself (printing, equality, hashing, a task's captures) first brings back every list only in GPU memory (`GpuFetchAll`).
3. **Only programs that use the GPU.** After dropping unreached code, a program with no other GPU op (no `gpu fn` it calls, nothing of `std.gpu`) has its tensor ops replaced: `matrix.gpu_id` gives `none`, `checked_id` its list, and its list slices are the CPU's (lowering writes a slice for the GPU wherever the program has a GPU `map`, and `std.tensor`'s random numbers have one, reached or not). Such a program never calls the GPU runtime, so it doesn't link it, and keeps its tensors on the CPU with `KAVACH_GPU=on` too: they can't be in GPU memory anyway.
4. **More operations** run there the same way: comparisons, `&`, `|`, `~`, `where`, `clamp`, conversions among the three number types, and `mean`, `var`, `std`, `argmin`, `argmax` along an axis. A `Bool` is one word there, as a `map` keeps it. `matrix.gpu_id<T, U>` takes the result's item type; `matrix.where_id<T>` takes three lists. Means and variances are exact sums the CPU divides and rounds once, as `std.tensor.exact` does.

## Consequences

- A chain of operations copies back once, at its end. Measured on the build server's software GPU (llvmpipe), eleven item-by-item operations on a million `Float32`s: 71 ms with 0254, 44 ms now; the CPU takes 28 ms there, so a real GPU is where it pays.
- A native `std.tensor` program with no GPU work no longer links the GPU runtime: a small one went from 8.7 MB to 1.9 MB (a program printing text alone is 0.8 MB).
- A GPU program pays a fetch check at each read of a tensor's numbers (one before a loop), and a print of a value holding a tensor brings back every list left only in GPU memory, a `map`'s too.
- A tensor inside an interface value is not found by the compiler: printing one may read numbers not brought back (15.10's open list).

## Alternatives considered

- **Mark lists only on the GPU in the object's header, and check it in the runtime's printing, equality and hashing.** Covers interface values too, but adds a check to the runtime's hottest list readers, and the kept table's lock can't be taken there.
- **Link the GPU runtime only when a tensor operation is reached, by a function pointer the GPU runtime sets.** The same rule as point 3, decided while running instead of while compiling, with more code.
- **Keep `KAVACH_GPU=on` sending a pure-tensor program's operations there.** Every `std.tensor` program would link the GPU runtime for a mode only tests use.
