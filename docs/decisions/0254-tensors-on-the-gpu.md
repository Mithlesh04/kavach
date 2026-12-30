# 0254. Tensors on the GPU through the runtime's own kernels

- **Status:** Proposed (2026-12-10)
- **Date:** 2026-12-10
- **Changes:** spec [15.10](../spec/15-gpu/10-tensors-on-the-gpu.md) and [14.33](../spec/14-standard-library/33-tensor/README.md); builds on [0136](0136-tensor-the-one-array-type.md) and [0172](0172-lists-kept-on-the-gpu.md)

## Context

`std.tensor` is Kavach code over flat lists, generic over the item type. The compiler chooses a GPU `map` by the call's span while checking, before a generic function's `T` is known, so no `map` inside `std.tensor` can run on the GPU. Spec 14.33 asked for tensors on the GPU "once they can stay there", with the CPU's results.

## Decision

1. **Fixed kernels in the runtime.** `runtime/gpu` writes one small WGSL kernel for each operation (item by item with broadcasting, `@`, `transpose`, a reduction along an axis) and item type (`Float32`, `Int32`, `UInt32`), run through `gpu.run`'s path (15.7). `std.tensor` reaches them through `matrix.gpu_id<T>(a, b, plan)`, which only the standard library may call, as it reaches `@` through `matrix.product_id`. It gives the result's numbers, or `none` for the CPU to do the operation as before.
2. **Only where the numbers are.** An operation goes to the GPU when one of its lists is kept in GPU memory (15.7), or with `KAVACH_GPU=on` or `check`. A tensor on the CPU stays there; no choice by size.
3. **Results kept and brought back.** The result is kept in GPU memory, so the next operation reads it there, and its numbers also come back at once. So every read of a tensor, by the program or by the runtime's equality and printing, sees them.
4. **The CPU again for every stop.** A whole-number overflow or division by zero stops the kernel; the operation then runs on the CPU, which panics with its own message and line.
5. **`check` compares.** With `KAVACH_GPU=check` the GPU's numbers wait while the CPU works the operation out, and `matrix.checked_id` compares them, as for a `map` (`GpuCheck`).
6. **Floats as a `gpu fn`'s.** `+`, `-`, `*` and `-a` give the CPU's bits; `/` and `@` follow 15.2 (last bits, a fused multiply and add). A `Float32` sum along an axis adds each lane exactly into 16-bit parts, as 0240's sum per key does, and the CPU rounds each lane once.

## Consequences

- Programs whose tensor data is on the GPU (made by GPU `map`s, kernels, or earlier tensor operations) keep their arithmetic, products, transposes and axis reductions there.
- Each result still crosses back to the CPU: a chain of cheap item-by-item operations is no faster than the CPU yet. Products and reductions, whose work grows faster than their results, gain.
- A native program that uses `std.tensor` links the GPU runtime, as the call into it is always there.
- Every tensor operation on the CPU builds a short plan list first and asks the runtime once.

## Alternatives considered

- **Choose generic `map`s per instance in the compiler.** The general way, and `map` and `filter` would follow; but the checker picks GPU calls by span before `T` is known, and the WGSL writer would need `T` settled per instance. Much larger.
- **Results only in GPU memory until read.** Faster chains, but every read of a tensor's items needs a fetch first, also inside the runtime's equality, hashing and printing of records. Kept for later (15.10's list).
- **Choose by size, as `map` does.** Uploading a tensor for one operation rarely pays; data that is on the GPU already is the case that does.
